//! Internal authenticated format. Only the random nonce, tag and ciphertext
//! leave this module. Format changes must preserve the row key to avoid races.
use aes_gcm::{Aes256Gcm, KeyInit, aead::AeadInOut};
use time::OffsetDateTime;
use tokio::time::Instant;
use zeroize::Zeroizing;

use super::{StoreError, StoreError::InvalidRecord, TICKET_KEY_BYTES, Ticket};
use crate::auth::{CLOCK_SKEW, response::MAX_TICKET_LIFETIME};

// NIST SP 800-38D §5.2.1 and §8.2.2. Use an independent 96-bit random IV
// for every transition, including retries, with the full 128-bit GCM tag.
const NONCE_BYTES: usize = 12;
const TAG_BYTES: usize = 16;
const OVERHEAD: usize = NONCE_BYTES + TAG_BYTES;
/// Maximum protected record size in bytes, including the nonce and authentication tag.
pub const MAX_RECORD_BYTES: usize = crate::http::DEFAULT_RESPONSE_LIMIT_BYTES;

const VERSION: u8 = 1;
const PENDING: u8 = 1;
const BLOCKED: u8 = 2;
const COOLDOWN: u8 = 3;
const READY: u8 = 4;

pub(super) enum Record<T = Ticket> {
    Pending,
    Blocked,
    Cooldown(OffsetDateTime),
    Ready(T),
}

impl Record<&Ticket> {
    pub(super) fn seal(
        &self,
        key: &[u8; TICKET_KEY_BYTES],
        scope: &[u8; 32],
    ) -> Result<Vec<u8>, StoreError> {
        let mut plain = Zeroizing::new(Vec::new());
        match self {
            Self::Pending => plain.extend([VERSION, PENDING]),
            Self::Blocked => plain.extend([VERSION, BLOCKED]),
            Self::Cooldown(until) => {
                plain.extend([VERSION, COOLDOWN]);
                plain.extend(until.unix_timestamp_nanos().to_be_bytes());
            }
            Self::Ready(ticket) => {
                let token = ticket.token.as_bytes();
                let sign = ticket.sign.as_bytes();
                let length = u32::try_from(token.len()).map_err(|_| InvalidRecord)?;
                plain.extend([VERSION, READY]);
                plain.extend(ticket.expires_at.unix_timestamp_nanos().to_be_bytes());
                plain.extend(length.to_be_bytes());
                // Reserve before copying either secret so no reallocation frees plaintext.
                plain.reserve_exact(token.len() + sign.len());
                plain.extend_from_slice(token);
                plain.extend_from_slice(sign);
            }
        }
        if plain.len() > MAX_RECORD_BYTES - OVERHEAD {
            return Err(InvalidRecord);
        }
        let mut nonce = [0; NONCE_BYTES];
        getrandom::fill(&mut nonce).map_err(|_| StoreError::Unavailable)?;
        let tag = Aes256Gcm::new(key.into())
            .encrypt_inout_detached((&nonce).into(), scope, plain.as_mut_slice().into())
            .map_err(|_| StoreError::Unavailable)?;
        Ok([nonce.as_slice(), tag.as_slice(), plain.as_slice()].concat())
    }
}

impl Record {
    pub(super) fn open(
        bytes: &[u8],
        key: &[u8; TICKET_KEY_BYTES],
        scope: &[u8; 32],
    ) -> Result<Self, StoreError> {
        if !(OVERHEAD..=MAX_RECORD_BYTES).contains(&bytes.len()) {
            return Err(InvalidRecord);
        }
        let (nonce, body) = bytes.split_at(NONCE_BYTES);
        let (tag, encrypted) = body.split_at(TAG_BYTES);
        // Own and erase the output buffer even when authentication fails.
        let mut plain = Zeroizing::new(encrypted.to_vec());
        Aes256Gcm::new(key.into())
            .decrypt_inout_detached(
                nonce.try_into().map_err(|_| InvalidRecord)?,
                scope,
                plain.as_mut_slice().into(),
                tag.try_into().map_err(|_| InvalidRecord)?,
            )
            .map_err(|_| InvalidRecord)?;
        Self::decode(&plain)
    }

    fn decode(bytes: &[u8]) -> Result<Self, StoreError> {
        match bytes {
            [VERSION, PENDING] => Ok(Self::Pending),
            [VERSION, BLOCKED] => Ok(Self::Blocked),
            [VERSION, COOLDOWN, rest @ ..] => Ok(Self::Cooldown(timestamp(rest)?)),
            [VERSION, READY, rest @ ..] => {
                let (expires, rest) = rest
                    .split_at_checked(size_of::<i128>())
                    .ok_or(InvalidRecord)?;
                let (length, rest) = rest
                    .split_first_chunk::<{ size_of::<u32>() }>()
                    .ok_or(InvalidRecord)?;
                let (token, sign) = rest
                    .split_at_checked(u32::from_be_bytes(*length) as usize)
                    .ok_or(InvalidRecord)?;
                let expires_at = timestamp(expires)?;
                let left = expires_at - OffsetDateTime::now_utc();
                if left > MAX_TICKET_LIFETIME + CLOCK_SKEW || token.is_empty() || sign.is_empty() {
                    return Err(InvalidRecord);
                }
                Ok(Self::Ready(Ticket {
                    token: Zeroizing::new(
                        str::from_utf8(token).map_err(|_| InvalidRecord)?.to_owned(),
                    ),
                    sign: Zeroizing::new(
                        str::from_utf8(sign).map_err(|_| InvalidRecord)?.to_owned(),
                    ),
                    expires_at,
                    deadline: Instant::now() + left.max(time::Duration::ZERO).unsigned_abs(),
                }))
            }
            _ => Err(InvalidRecord),
        }
    }
}

fn timestamp(bytes: &[u8]) -> Result<OffsetDateTime, StoreError> {
    let nanos = i128::from_be_bytes(bytes.try_into().map_err(|_| InvalidRecord)?);
    OffsetDateTime::from_unix_timestamp_nanos(nanos).map_err(|_| InvalidRecord)
}

#[cfg(all(test, feature = "openssl"))]
#[test]
fn openssl_and_rustcrypto_share_the_same_record_format() {
    use openssl::symm::{Cipher, decrypt_aead, encrypt_aead};

    let key = [7; TICKET_KEY_BYTES];
    let scope = [3; 32];
    let sealed = Record::Pending.seal(&key, &scope).unwrap();
    let (nonce, body) = sealed.split_at(NONCE_BYTES);
    let (tag, ciphertext) = body.split_at(TAG_BYTES);
    let cipher = Cipher::aes_256_gcm();
    let plain = decrypt_aead(cipher, &key, Some(nonce), &scope, ciphertext, tag).unwrap();
    assert_eq!(plain, [VERSION, PENDING]);

    let mut other_nonce = [0; NONCE_BYTES];
    getrandom::fill(&mut other_nonce).unwrap();
    let mut tag = [0; TAG_BYTES];
    let ciphertext = encrypt_aead(
        cipher,
        &key,
        Some(&other_nonce),
        &scope,
        &[VERSION, BLOCKED],
        &mut tag,
    )
    .unwrap();
    let legacy = [other_nonce.as_slice(), &tag, &ciphertext].concat();
    assert!(matches!(
        Record::open(&legacy, &key, &scope),
        Ok(Record::Blocked)
    ));
}

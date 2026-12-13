//! Two real processes contend for one synthetic signer and service.
use super::*;
use std::{
    env,
    fs::{self, File},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, FileExt, OpenOptionsExt},
    path::PathBuf,
    process::{Command, Stdio},
};

const WORKER_PATH: &str = "ARCA_RS_TEST_SHARED_RECORD";
const WORKERS: u8 = 2;

// One test-only file holds two counters (initial reads, logins) and the opaque row.
struct Store(PathBuf);

impl Store {
    fn locked(&self) -> (File, [u8; 2], Vec<u8>) {
        let mut file = File::options()
            .read(true)
            .write(true)
            .open(&self.0)
            .unwrap();
        file.lock().unwrap();
        let mut counters = [0; 2];
        file.read_exact(&mut counters).unwrap();
        let mut row = Vec::new();
        file.read_to_end(&mut row).unwrap();
        (file, counters, row)
    }
}

impl TicketStore for Store {
    fn authorize<'a>(&'a self, _: &'a TicketScope) -> StoreFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }

    fn load<'a>(&'a self, _: &'a TicketScope) -> StoreFuture<'a, Option<Vec<u8>>> {
        Box::pin(async move {
            let (file, [reads, logins], row) = self.locked();
            if !row.is_empty() {
                return Ok(Some(row));
            }
            file.write_all_at(&[reads + 1, logins], 0).unwrap();
            drop(file);
            // Neither process can reserve the row until both saw it empty.
            tokio::time::timeout(Duration::from_secs(10), async {
                while self.locked().1[0] < WORKERS {
                    tokio::time::sleep(Duration::from_millis(1)).await;
                }
            })
            .await
            .unwrap();
            Ok(None)
        })
    }

    fn compare_exchange<'a>(
        &'a self,
        _: &'a TicketScope,
        expected: Option<&'a [u8]>,
        replacement: &'a [u8],
    ) -> StoreFuture<'a, bool> {
        Box::pin(async move {
            let (file, counters, row) = self.locked();
            if (!row.is_empty()).then_some(row.as_slice()) != expected {
                return Ok(false);
            }
            let offset = counters.len() as u64;
            file.write_all_at(replacement, offset).unwrap();
            file.set_len(offset + replacement.len() as u64).unwrap();
            file.sync_data().unwrap();
            Ok(true)
        })
    }
}

async fn worker(store: Arc<Store>) {
    let mut key = Zeroizing::new([0; TICKET_KEY_BYTES]);
    std::io::stdin().read_exact(key.as_mut()).unwrap();
    let shared = Shared::new(store.clone(), &key);
    let scope = TicketScope {
        environment: Environment::Homologation,
        service: "wsfe",
        certificate: [1; 32],
        represented: "20123456786".parse().unwrap(),
    };
    let ticket = shared
        .resolve(&scope, async move {
            let (file, [reads, logins], reservation) = store.locked();
            assert!(!reservation.is_empty());
            file.write_all_at(&[reads, logins + 1], 0).unwrap();
            drop(file);
            response::parse(&crate::auth::test_response(), OffsetDateTime::now_utc())
        })
        .await
        .unwrap();
    assert!(ticket.token() == "sample-token");
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0.join("row"));
        let _ = fs::remove_dir(&self.0);
    }
}

#[tokio::test]
async fn one_login_across_processes() {
    if let Some(path) = env::var_os(WORKER_PATH) {
        return worker(Arc::new(Store(path.into()))).await;
    }

    let mut suffix = [0; 16];
    openssl::rand::rand_bytes(&mut suffix).unwrap();
    let dir = env::temp_dir().join(format!("arca-rs-{:x}", u128::from_ne_bytes(suffix)));
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let scratch = Scratch(dir);
    let store = Store(scratch.0.join("row"));
    File::options()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&store.0)
        .unwrap()
        .write_all(&[0; 2])
        .unwrap();
    let mut key = Zeroizing::new([0; TICKET_KEY_BYTES]);
    openssl::rand::rand_bytes(key.as_mut()).unwrap();
    let mut children = Vec::new();
    for _ in 0..WORKERS {
        let mut child = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "auth::shared::process_tests::one_login_across_processes",
                "--nocapture",
            ])
            .env(WORKER_PATH, &store.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(key.as_ref()).unwrap();
        children.push(child);
    }
    let mut success = true;
    for mut child in children {
        success &= child.wait().unwrap().success();
    }
    assert!(success);
    let (_, counters, row) = store.locked();
    assert_eq!(counters, [WORKERS, 1]);
    assert!(!row.is_empty());
}

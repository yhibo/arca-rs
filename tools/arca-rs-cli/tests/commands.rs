//! Black-box tests. All keys and certificate material are temporary and synthetic.
#[cfg(feature = "openssl")]
use openssl::{
    asn1::{Asn1Integer, Asn1Time},
    bn::BigNum,
    hash::MessageDigest,
    nid::Nid,
    pkcs12::Pkcs12,
    pkey::PKey,
    rsa::Rsa,
    symm::Cipher,
    x509::{X509, X509Name, X509Req},
};
use serde_json::Value;
use std::{
    fs,
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(args: &[&str], data: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_arca"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if !data.is_empty() {
        child.stdin.take().unwrap().write_all(data).unwrap();
    }
    child.wait_with_output().unwrap()
}

#[test]
fn exact_catalog_and_minimal_installation() {
    let out = run(&["status", "wsfev1", "FECAESolicitar"], b"");
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["catalog_source"], "workspace");
    assert_eq!(result["cli_version"], env!("CARGO_PKG_VERSION"));
    let sdk = result["manifest_sdk_requirement"].as_str().unwrap();
    assert!(!sdk.is_empty());
    let out = run(&["manifest", "wscpe", "wsct", "wsaa", "wscpe"], b"");
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "arca-rs = {{ version = \"{sdk}\", default-features = false, features = [\"agriculture\", \"invoicing\"] }}\n"
        )
    );
    let out = run(&["manifest", "wsfev1"], b"");
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!("arca-rs = {{ version = \"{sdk}\", default-features = false }}\n")
    );
    assert_eq!(result["homologation"], "No");
    assert!(result["local"].as_str().unwrap().ends_with("write"));
    let unsupported = run(&["status", "wsfecredagente", "obtenerCuitsEmisores"], b"");
    assert_eq!(
        serde_json::from_slice::<Value>(&unsupported.stdout).unwrap()["implementation"],
        "No"
    );
    assert_eq!(run(&["manifest", "production"], b"").status.code(), Some(1));
    assert_eq!(run(&["unknown"], b"").status.code(), Some(2));
}

#[test]
fn digital_notices_and_consuming_pending_items_are_not_plain_reads() {
    for (service, method, effect) in [
        ("wsrgiva", "consultarConstanciaPorLote_v2", "write"),
        ("wutidestinaciones", "ListaDetallada", "write"),
        ("wutidestinaciones", "PndListaDetallada", "read"),
    ] {
        let output = run(&["status", service, method], b"");
        assert!(output.status.success());
        let row: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert!(row["local"].as_str().unwrap().ends_with(effect));
    }
}

// Public test vector from the ARCA QR v1 specification.
const EXAMPLE: &[u8] = br#"{"ver":1,"fecha":"2020-10-13","cuit":30000000007,"ptoVta":10,"tipoCmp":1,"nroCmp":94,"importe":12100,"moneda":"DOL","ctz":65,"tipoDocRec":80,"nroDocRec":20000000001,"tipoCodAut":"E","codAut":70417054367476}"#;

#[test]
fn batch_validates_every_row_before_output() {
    let data = EXAMPLE;
    let out = run(&["qr", "encode"], data);
    assert!(out.stdout.starts_with(b"https://www.arca.gob.ar/fe/qr/?p="));
    let decoded = run(&["qr", "decode"], &out.stdout);
    assert_eq!(decoded.stdout, [data, b"\n"].concat());
    let mixed = run(
        &["qr", "check"],
        &[out.stdout.as_slice(), data, b"\n"].concat(),
    );
    assert_eq!(mixed.stdout, b"{\"valid_structure\":true}\n".repeat(2));
    let bad = run(
        &["qr", "decode"],
        &[out.stdout.as_slice(), b"PRIVATE_INPUT\n"].concat(),
    );
    assert_eq!(bad.status.code(), Some(1));
    assert!(bad.stdout.is_empty());
    assert_eq!(bad.stderr, b"Invalid or unavailable input\n");
}

#[test]
fn preview_is_a_draft_even_for_a_structurally_valid_qr() {
    let url = run(&["qr", "encode"], EXAMPLE);
    assert!(url.status.success());
    for medium in ["a4", "58", "80"] {
        let out = run(&["preview", medium], EXAMPLE);
        assert!(out.status.success());
        assert!(out.stdout.starts_with(b"%PDF-"));
        let from_url = run(&["preview", medium], &url.stdout);
        assert!(from_url.status.success());
        assert_eq!(from_url.stdout, out.stdout);
        let content = String::from_utf8_lossy(&out.stdout);
        for label in [
            "BORRADOR - SIN VALIDEZ",
            "VISTA PREVIA",
            "Tipo 001",
            "Fecha 2020-10-13",
            "TOTAL DOL 12100.00",
        ] {
            assert!(content.contains(label), "missing {label} on {medium}");
        }
        for omitted in [
            "ORIGINAL",
            "DUPLICADO",
            "/QR",
            "/Image",
            "CAE",
            "70417054367476",
            "30000000007",
            "20000000001",
            "00010-00000094",
        ] {
            assert!(!content.contains(omitted), "unexpected field on {medium}");
        }
    }
    let invalid = run(&["preview", "a4"], b"PRIVATE_INPUT");
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    assert_eq!(invalid.stderr, b"Invalid or unavailable input\n");
}

#[cfg(feature = "openssl")]
#[test]
fn local_credentials_and_csr_without_fiscal_access() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = tempfile::tempdir()?;
    let path = |name: &str| tmp.path().join(name).to_str().unwrap().to_owned();
    let key = PKey::from_rsa(Rsa::generate(2048)?)?;
    let mut name = X509Name::builder()?;
    name.append_entry_by_nid(Nid::COMMONNAME, "offline.example")?;
    let name = name.build();
    let mut cert = X509::builder()?;
    let serial = BigNum::from_u32(1)?;
    cert.set_serial_number(Asn1Integer::from_bn(&serial)?.as_ref())?;
    cert.set_version(2)?;
    cert.set_issuer_name(&name)?;
    cert.set_subject_name(&name)?;
    cert.set_pubkey(&key)?;
    cert.set_not_before(Asn1Time::days_from_now(0)?.as_ref())?;
    cert.set_not_after(Asn1Time::days_from_now(10)?.as_ref())?;
    cert.sign(&key, MessageDigest::sha256())?;
    let cert = cert.build();
    let pass = "test-only";
    let certfile = path("crt");
    let encrypted = path("encrypted");
    let plain = path("plain");
    let bundle = path("pfx");
    fs::write(&certfile, cert.to_pem()?)?;
    fs::write(
        &encrypted,
        key.private_key_to_pem_pkcs8_passphrase(Cipher::aes_256_cbc(), pass.as_bytes())?,
    )?;
    fs::write(&plain, key.private_key_to_pem_pkcs8()?)?;
    fs::write(
        &bundle,
        Pkcs12::builder()
            .pkey(&key)
            .cert(&cert)
            .build2(pass)?
            .to_der()?,
    )?;
    for out in [
        run(&["doctor", "pem", &certfile, &plain], b""),
        run(
            &["doctor", "encrypted", &certfile, &encrypted],
            b"test-only\r\n",
        ),
        run(&["doctor", "pfx", &bundle], pass.as_bytes()),
    ] {
        assert!(out.status.success());
        let json: Value = serde_json::from_slice(&out.stdout)?;
        assert_eq!(json["pair_valid"], true);
        assert_eq!(json["within_30_days"], true);
        assert_eq!(json["authority_checked"], false);
        assert!(!String::from_utf8(out.stdout)?.contains("offline.example"));
    }
    for out in [
        run(&["doctor", "encrypted", &certfile, &plain], pass.as_bytes()),
        run(&["doctor", "pfx", &bundle], b"invalid\0pass"),
        run(&["doctor", "encrypted", &certfile, &encrypted], b""),
        run(
            &["doctor", "encrypted", &certfile, &encrypted],
            b"incorrect",
        ),
    ] {
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8(out.stderr)?.contains(pass));
    }
    let subject = path("subject");
    fs::write(
        &subject,
        br#"{"organization":"Example","common_name":"test","cuit":"30000000007"}"#,
    )?;
    let out = run(&["csr", &subject, &encrypted], pass.as_bytes());
    assert!(out.status.success(), "CSR generation failed");
    let req = X509Req::from_pem(&out.stdout)?;
    assert_eq!(req.version(), 0);
    assert!(req.verify(&key)?);
    assert_eq!(
        req.subject_name()
            .entries_by_nid(Nid::SERIALNUMBER)
            .next()
            .unwrap()
            .data()
            .as_slice(),
        b"CUIT 30000000007"
    );
    assert!(
        !run(&["csr", &subject, &plain], pass.as_bytes())
            .status
            .success()
    );
    Ok(())
}

const HEADER: &str = "ver,fecha,cuit,ptoVta,tipoCmp,nroCmp,importe,moneda,ctz,tipoDocRec,nroDocRec,tipoCodAut,codAut";
const ROW: &str = "1,2020-10-13,30000000007,10,1,94,12100,DOL,65,80,20000000001,E,70417054367476";

#[test]
fn qr_csv_is_equivalent_to_json_and_works_from_files() {
    let quoted = ROW.replace("12100", "\"12100.00\"");
    let input = format!("{HEADER}\r\n{quoted}\r\n{ROW}\r\n");
    let out = run(&["qr", "decode", "--csv"], input.as_bytes());
    assert!(out.status.success());
    assert_eq!(out.stdout, [EXAMPLE, b"\n"].concat().repeat(2));
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("batch");
    let path = path.to_str().unwrap();
    fs::write(path, input).unwrap();
    let file = run(&["qr", "encode", "--csv", "--input", path], b"");
    assert!(file.status.success());
    assert_eq!(
        file.stdout,
        run(&["qr", "encode"], EXAMPLE).stdout.repeat(2)
    );
    fs::write(path, EXAMPLE).unwrap();
    let json = run(&["qr", "check", "--input", path], b"");
    assert_eq!(json.stdout, b"{\"valid_structure\":true}\n");
    assert_eq!(run(&["qr", "check", "--input"], b"").status.code(), Some(2));
}

#[test]
fn qr_csv_preserves_decimal_amount_and_optional_recipient() {
    let row = ROW
        .replace("12100", "9999999999999.99")
        .replace(",80,20000000001,E,", ",,,A,");
    let input = format!("{HEADER}\n{row}");
    let out = run(&["qr", "decode", "--csv"], input.as_bytes());
    assert!(out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"importe\":9999999999999.99"));
    assert!(json.contains("\"tipoCodAut\":\"A\""));
    assert!(!json.contains("tipoDocRec"));
    assert!(!json.contains("nroDocRec"));
}

#[test]
fn qr_csv_rejects_a_whole_batch_on_bad_header_or_row() {
    for bad in [
        HEADER.to_owned(),
        format!("{}\n{ROW}", HEADER.replace("ptoVta", "tipoCmp")),
        format!("{HEADER}\n{ROW}\n{ROW},"),
        format!("{HEADER}\n{ROW}\n{}", ROW.replace("12100", "1E3")),
        format!("{HEADER}\n{ROW}\n{}", ROW.replace("12100", "\"12100")),
        format!("{HEADER}\n{ROW}\n{}", ROW.replace(",80,", ",,")),
        format!("{HEADER}\n{ROW}\n{}", ROW.replace(",10,", ",+10,")),
        format!("{HEADER}\n{ROW}\n{}", ROW.replace(",10,", ",=10,")),
        format!("{HEADER}\n{ROW}\n{}", ROW.replace("DOL", "PRIVATE_INPUT")),
        format!("{HEADER}\n{}", format!("{ROW}\n").repeat(10_001)),
    ] {
        let result = run(&["qr", "check", "--csv"], bad.as_bytes());
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty());
        assert!(matches!(
            result.stderr.as_slice(),
            b"Invalid or unavailable input\n" | b"Input limit exceeded\n"
        ));
    }
}

#[cfg(feature = "openssl")]
#[test]
fn anchored_chain_and_overlapping_rotation() -> Result<(), Box<dyn std::error::Error>> {
    use openssl::x509::extension::{BasicConstraints, KeyUsage};
    let temp = tempfile::tempdir()?;
    let path = |name: &str| temp.path().join(name).to_str().unwrap().to_owned();
    let root_key = PKey::from_rsa(Rsa::generate(2048)?)?;
    let mut name = X509Name::builder()?;
    name.append_entry_by_nid(Nid::COMMONNAME, "fixture anchor")?;
    let name = name.build();
    let mut root = X509::builder()?;
    root.set_version(2)?;
    let serial = BigNum::from_u32(1)?;
    root.set_serial_number(Asn1Integer::from_bn(&serial)?.as_ref())?;
    root.set_subject_name(&name)?;
    root.set_issuer_name(&name)?;
    root.set_pubkey(&root_key)?;
    root.set_not_before(Asn1Time::days_from_now(0)?.as_ref())?;
    root.set_not_after(Asn1Time::days_from_now(365)?.as_ref())?;
    root.append_extension(BasicConstraints::new().critical().ca().build()?)?;
    root.append_extension(KeyUsage::new().critical().key_cert_sign().build()?)?;
    root.sign(&root_key, MessageDigest::sha256())?;
    let root = root.build();
    let ca = path("anchor");
    fs::write(&ca, root.to_pem()?)?;
    let issue = |serial: u32, days, holder: &str| -> Result<_, Box<dyn std::error::Error>> {
        let key = PKey::from_rsa(Rsa::generate(2048)?)?;
        let mut subject = X509Name::builder()?;
        subject.append_entry_by_nid(Nid::SERIALNUMBER, holder)?;
        let mut leaf = X509::builder()?;
        leaf.set_version(2)?;
        let number = BigNum::from_u32(serial)?;
        leaf.set_serial_number(Asn1Integer::from_bn(&number)?.as_ref())?;
        leaf.set_issuer_name(root.subject_name())?;
        leaf.set_subject_name(&subject.build())?;
        leaf.set_pubkey(&key)?;
        leaf.set_not_before(Asn1Time::days_from_now(0)?.as_ref())?;
        leaf.set_not_after(Asn1Time::days_from_now(days)?.as_ref())?;
        leaf.append_extension(BasicConstraints::new().critical().build()?)?;
        leaf.sign(&root_key, MessageDigest::sha256())?;
        let cert = leaf.build();
        let pem = path(&format!("leaf-{serial}"));
        fs::write(&pem, cert.to_pem()?)?;
        Ok((pem, cert, key))
    };
    let owner = "CUIT 30000000007";
    let (old, _, _) = issue(2, 1, owner)?;
    let (new, cert, key) = issue(3, 90, owner)?;
    let (other, _, _) = issue(4, 120, "CUIT 20000000001")?;
    let pass = "fixture-only";
    let pfx = path("bundle");
    let mut chain = openssl::stack::Stack::new()?;
    chain.push(root)?;
    fs::write(
        &pfx,
        Pkcs12::builder()
            .cert(&cert)
            .pkey(&key)
            .ca(chain)
            .build2(pass)?
            .to_der()?,
    )?;
    let inspect = |anchor: &str| {
        run(
            &["doctor", "--trust", "homologation", anchor, "pfx", &pfx],
            pass.as_bytes(),
        )
    };
    let result = inspect(&ca);
    assert!(result.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout)?["authority_checked"],
        true
    );
    assert!(!inspect(&old).status.success());
    let rotate = |a: &str, b: &str| run(&["rotation", "homologation", &ca, a, b], b"");
    let out = rotate(&old, &new);
    assert!(out.status.success());
    let json: Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(json["activated"], false);
    assert_eq!(json["service_access_checked"], false);
    assert!(!String::from_utf8(out.stdout)?.contains(owner));
    for result in [rotate(&old, &other), rotate(&old, &old), rotate(&new, &old)] {
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
    }
    Ok(())
}

#[cfg(feature = "checks")]
#[test]
fn voucher_preflight_never_reports_authorization_or_echoes_input() {
    let command = ["qr", "wscdc", "--original-currency"];
    let report = b"{\"valid_request\":true,\"submitted\":false,\"authorization\":\"unchecked\"}\n";
    let pesos = std::str::from_utf8(EXAMPLE)
        .unwrap()
        .replace("DOL", "PES")
        .replace("\"ctz\":65", "\"ctz\":1");
    let csv = format!("{HEADER}\n{ROW}\n");
    assert_eq!(
        run(
            &["qr", "wscdc", "--original-currency", "--csv"],
            csv.as_bytes()
        )
        .stdout,
        report
    );
    let dollar = run(&["qr", "wscdc"], EXAMPLE);
    assert_eq!(dollar.status.code(), Some(1));
    assert!(dollar.stdout.is_empty());
    assert_eq!(run(&["qr", "wscdc"], pesos.as_bytes()).stdout, report);
    let qr = run(&["qr", "encode"], EXAMPLE);
    let data = [qr.stdout.as_slice(), EXAMPLE, b"\n"].concat();
    let result = run(&command, &data);
    assert!(result.status.success());
    assert_eq!(result.stdout, report.repeat(2));
    assert!(result.stderr.is_empty());
    let mixed = run(&command, &[data.as_slice(), b"PRIVATE_INPUT"].concat());
    assert_eq!(mixed.status.code(), Some(1));
    assert!(mixed.stdout.is_empty());
    assert_eq!(mixed.stderr, b"Invalid or unavailable input\n");
}

#[cfg(not(feature = "checks"))]
#[test]
fn offline_voucher_preflight_is_opt_in() {
    let result = run(&["qr", "wscdc"], b"");
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
}

#[cfg(not(feature = "openssl"))]
#[test]
fn openssl_only_commands_never_silently_skip_trust_checks() {
    for args in [
        &["doctor", "pfx", "unused"][..],
        &[
            "doctor",
            "--trust",
            "homologation",
            "unused",
            "pem",
            "unused",
            "unused",
        ],
        &["rotation", "homologation", "unused", "unused", "unused"],
    ] {
        let result = run(args, b"");
        assert!(!result.status.success());
        assert!(result.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&result.stderr)
                .to_ascii_lowercase()
                .contains("openssl")
        );
    }
}

#[test]
fn rustcrypto_doctor_and_signed_csr_preserve_literal_subject_fields() {
    use pkcs8::{
        EncodePrivateKey, PrivateKeyInfoRef,
        der::{
            Decode, DecodePem, Encode, EncodePem, Tag, Tagged, oid::db::rfc4519,
            pem::LineEnding::LF,
        },
        pkcs5::pbes2::Parameters,
    };
    use rsa::{
        PrivateKey,
        pkcs1v15::{Signature, SigningKey, VerifyingKey},
        signature::Verifier,
    };
    use sha2::Sha256;
    use x509_cert::{
        builder::{Builder, CertificateBuilder, profile::cabf::Root},
        request::{CertReq, Version},
        spki::SubjectPublicKeyInfoOwned,
        time::Validity,
    };

    let tmp = tempfile::tempdir().unwrap();
    let path = |name: &str| tmp.path().join(name).to_str().unwrap().to_owned();
    let key = PrivateKey::new(&mut getrandom::SysRng, 2048).unwrap();
    let public = SubjectPublicKeyInfoOwned::from_key(&key.to_public_key()).unwrap();
    let name = "CN=offline.example,O=Test,C=AR".parse().unwrap();
    let cert = CertificateBuilder::new(
        Root::new(true, name).unwrap(),
        1u32.into(),
        Validity::from_now(time::Duration::days(10).unsigned_abs()).unwrap(),
        public.clone(),
    )
    .unwrap()
    .build(&SigningKey::<Sha256>::new(key.clone()))
    .unwrap();
    let certfile = path("cert");
    let encrypted = path("encrypted");
    let plain = path("plain");
    fs::write(&certfile, cert.to_pem(LF).unwrap()).unwrap();
    fs::write(&plain, key.to_pkcs8_pem(LF).unwrap().as_bytes()).unwrap();

    let password = b"synthetic-passphrase";
    let mut salt = [0; 16];
    let mut iv = [0; 16];
    getrandom::fill(&mut salt).unwrap();
    getrandom::fill(&mut iv).unwrap();
    // Keep this disposable fixture inexpensive. The keygen command uses production parameters.
    let params = Parameters::generate_pbkdf2_sha256_aes256cbc(2048, &salt, iv).unwrap();
    let encoded = key.to_pkcs8_der().unwrap();
    let pem = PrivateKeyInfoRef::from_der(encoded.as_bytes())
        .unwrap()
        .encrypt_with_params(params, password)
        .unwrap()
        .to_pem("ENCRYPTED PRIVATE KEY", LF)
        .unwrap();
    fs::write(&encrypted, pem.as_bytes()).unwrap();
    for output in [
        run(&["doctor", "pem", &certfile, &plain], b""),
        run(&["doctor", "encrypted", &certfile, &encrypted], password),
    ] {
        assert!(output.status.success());
        let summary: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(summary["pair_valid"], true);
        assert_eq!(summary["within_30_days"], true);
        assert_eq!(summary["authority_checked"], false);
        assert!(summary["environment"].is_null());
        assert!(
            !String::from_utf8(output.stdout)
                .unwrap()
                .contains("offline.example")
        );
    }

    let subject = path("subject");
    let organization = "Pan + Café, CN=literal";
    fs::write(
        &subject,
        serde_json::json!({
            "organization": organization,
            "common_name": "example=one",
            "cuit": "30000000007"
        })
        .to_string(),
    )
    .unwrap();
    let out = run(&["csr", &subject, &encrypted], password);
    assert!(out.status.success());
    let req = CertReq::from_pem(&out.stdout).unwrap();
    assert_eq!(req.info.version, Version::V1);
    assert_eq!(req.info.public_key, public);
    assert!(req.info.attributes.is_empty());
    let fields: Vec<_> = req.info.subject.iter().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0].oid, rfc4519::COUNTRY_NAME);
    assert_eq!(fields[0].value.value(), b"AR");
    assert_eq!(fields[1].oid, rfc4519::ORGANIZATION_NAME);
    assert_eq!(fields[1].value.value(), organization.as_bytes());
    assert_eq!(fields[2].oid, rfc4519::COMMON_NAME);
    assert_eq!(fields[2].value.value(), b"example=one");
    assert_eq!(fields[3].oid, rfc4519::SERIAL_NUMBER);
    assert_eq!(fields[3].value.tag(), Tag::PrintableString);
    assert_eq!(fields[3].value.value(), b"CUIT 30000000007");
    let signature = Signature::try_from(req.signature.as_bytes().unwrap()).unwrap();
    VerifyingKey::<Sha256>::new(key.to_public_key())
        .verify(&req.info.to_der().unwrap(), &signature)
        .unwrap();
    for output in [
        run(&["csr", &subject, &plain], password),
        run(&["csr", &subject, &encrypted], b"incorrect"),
        run(&["csr", &subject, &encrypted], b""),
        run(&["doctor", "encrypted", &certfile, &plain], password),
    ] {
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(
            !String::from_utf8(output.stderr)
                .unwrap()
                .contains("synthetic")
        );
    }
}

//! Race independent executables using the same private primary.
use super::*;
use std::{fs, io::Write, process::Stdio};
use tokio::time::{sleep, timeout};

const TEST: &str = "postgres::processes::concurrent_processes";
const WORKER: &str = "ARCA_SQLX_FIXTURE_WORKER";

async fn wait_for(file: &str) -> TestResult {
    timeout(Duration::from_secs(60), async {
        while !std::path::Path::new(file).exists() {
            sleep(Duration::from_millis(10)).await;
        }
    })
    .await?;
    Ok(())
}

async fn compete(label: &str) -> TestResult {
    assert!(matches!(label, "a" | "b"));
    let mut command = String::new();
    std::io::stdin().read_line(&mut command)?;
    assert_eq!(command, "run fixture\n");
    let dir = env::current_dir()?;
    assert!(dir.starts_with(std::path::Path::new("/tmp").canonicalize()?));
    assert!(
        dir.file_name()
            .unwrap()
            .as_encoded_bytes()
            .starts_with(b"arca-sqlx-")
    );
    let pool = connect_socket(&dir, 5432, "app").await?;
    let store = adapter(&pool, PRINCIPAL, ISSUER, 1);
    store.authorize_key(SCOPE).await?;
    fs::write(format!("{label}.ready"), [])?;
    wait_for("a.ready").await?;
    wait_for("b.ready").await?;
    let result = store.exchange_key(SCOPE, None, label.as_bytes()).await?;
    fs::write(format!("{label}.result"), [u8::from(result)])?;
    for _ in 0..64 {
        let value = store.load_key(SCOPE).await?.unwrap();
        assert!(matches!(value.as_slice(), b"a" | b"b"));
        assert!(!store.exchange_key(SCOPE, None, label.as_bytes()).await?);
    }
    pool.close().await;
    Ok(())
}

#[tokio::test]
#[ignore = "requires disposable local PostgreSQL and child processes"]
async fn concurrent_processes() -> TestResult {
    if let Ok(label) = env::var(WORKER) {
        return compete(&label).await;
    }
    if isolated_test(TEST)? {
        return Ok(());
    }
    let server = Server::start();
    let admin = provision(&server).await?;
    let dir = server.0.path();
    let mut children = Vec::new();
    for label in ["a", "b"] {
        let mut child = isolated(env::current_exe()?)
            .args(["--ignored", "--exact", TEST])
            .current_dir(dir)
            .env(WORKER, label)
            .stdin(Stdio::piped())
            .spawn()?;
        child.stdin.take().unwrap().write_all(b"run fixture\n")?;
        children.push(child);
    }
    for mut child in children {
        assert!(child.wait()?.success());
    }
    let a = fs::read(dir.join("a.result"))?;
    let b = fs::read(dir.join("b.result"))?;
    let winner = match (a.as_slice(), b.as_slice()) {
        ([1], [0]) => b"a",
        ([0], [1]) => b"b",
        _ => panic!("exactly one process should create the record"),
    };
    let pool = server.connect("app").await?;
    let reader = adapter(&pool, PRINCIPAL, ISSUER, 1);
    assert_eq!(
        reader.load_key(SCOPE).await?.as_deref(),
        Some(winner.as_slice())
    );
    pool.close().await;
    admin.close().await;
    Ok(())
}

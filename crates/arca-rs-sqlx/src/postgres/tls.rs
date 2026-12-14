//! A private CA, a server with IP SAN, and a client authenticating as app.
//! All files live in the test cluster; no existing credentials are consulted.
use super::*;
use std::{fs, net::TcpListener, path::Path};

fn certificates(dir: &Path) -> TestResult {
    let run = |args: &[&str]| -> std::io::Result<()> {
        let output = isolated("openssl").current_dir(dir).args(args).output()?;
        assert!(
            output.status.success(),
            "ephemeral certificate setup failed"
        );
        Ok(())
    };
    run(&[
        "req",
        "-x509",
        "-newkey",
        "rsa:2048",
        "-nodes",
        "-subj",
        "/CN=Fixture CA",
        "-keyout",
        "ca.key",
        "-out",
        "ca.crt",
        "-days",
        "1",
        "-addext",
        "basicConstraints=critical,CA:TRUE",
    ])?;
    for (name, common_name, serial, usage) in [
        (
            "server",
            "/CN=localhost",
            "2",
            "serverAuth\nsubjectAltName=IP:127.0.0.1",
        ),
        ("client", "/CN=app", "3", "clientAuth"),
    ] {
        let key = format!("{name}.key");
        run(&[
            "req",
            "-new",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-subj",
            common_name,
            "-keyout",
            &key,
            "-out",
            "request.csr",
        ])?;
        fs::set_permissions(dir.join(&key), Permissions::from_mode(0o600))?;
        fs::write(
            dir.join("extensions"),
            format!("basicConstraints=CA:FALSE\nextendedKeyUsage={usage}\n"),
        )?;
        run(&[
            "x509",
            "-req",
            "-in",
            "request.csr",
            "-CA",
            "ca.crt",
            "-CAkey",
            "ca.key",
            "-set_serial",
            serial,
            "-days",
            "1",
            "-extfile",
            "extensions",
            "-out",
            &format!("{name}.crt"),
        ])?;
    }
    Ok(())
}

#[tokio::test]
#[ignore = "requires PostgreSQL with TLS and OpenSSL 3 or newer"]
async fn verified_tcp() -> TestResult {
    if isolated_test("postgres::tls::verified_tcp")? {
        return Ok(());
    }
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    let server = Server::initialize(port);
    let dir = server.0.path();
    certificates(dir)?;
    fs::write(
        dir.join("pg_hba.conf"),
        "local all all trust\nhostssl postgres app 127.0.0.1/32 cert\n",
    )?;
    drop(listener);
    server.launch(&format!("-c listen_addresses=127.0.0.1 -p {port} -c unix_socket_directories=. -c unix_socket_permissions=0700 -c ssl=on -c ssl_ca_file=ca.crt"));
    let admin = provision(&server).await?;
    let options = PgConnectOptions::new_without_pgpass()
        .host("127.0.0.1")
        .port(port)
        .database("postgres")
        .username("app")
        .ssl_mode(PgSslMode::VerifyFull)
        .ssl_client_cert(dir.join("client.crt"))
        .ssl_client_key(dir.join("client.key"))
        .disable_statement_logging();
    let pool = || {
        PgPoolOptions::new()
            .max_connections(1)
            .acquire_timeout(DEADLINE)
    };
    assert!(pool().connect_with(options.clone()).await.is_err());
    let worker = pool()
        .connect_with(options.ssl_root_cert(dir.join("ca.crt")))
        .await?;
    let store = adapter(&worker, PRINCIPAL, ISSUER, 1);
    assert!(store.exchange_key(SCOPE, None, b"sealed").await?);
    assert_eq!(
        store.load_key(SCOPE).await?.as_deref(),
        Some(b"sealed".as_slice())
    );
    sqlx::query("GRANT SELECT ON arca_wsaa.grants TO app")
        .execute(&admin)
        .await?;
    assert_eq!(
        store.authorize_key(SCOPE).await,
        Err(StoreError::Unavailable)
    );
    worker.close().await;
    admin.close().await;
    Ok(())
}

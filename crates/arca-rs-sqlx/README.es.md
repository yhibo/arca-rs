# arca-rs-sqlx · PostgreSQL con SQLx

[English](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/README.md) · [Implementación](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/src/lib.rs) · [Contrato con PostgreSQL](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/src/postgres.rs) · [crates.io](https://crates.io/crates/arca-rs-sqlx) · [docs.rs](https://docs.rs/arca-rs-sqlx/)

Usá tu `PgPool` de SQLx 0.9.1 para compartir tickets WSAA cifrados entre procesos. Este adaptador requiere **Rust 1.94** o posterior. El SDK y el [adaptador con deadpool](https://crates.io/crates/arca-rs-postgres) admiten Rust 1.90.

Elegí el proveedor TLS para PostgreSQL por separado. El SDK usa RustCrypto y rustls por defecto. Este ejemplo activa `tls-native-tls` de SQLx, que puede requerir bibliotecas del sistema como OpenSSL.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false }
arca-rs-sqlx = "0.2.0"
sqlx = { version = "0.9.1", default-features = false, features = ["postgres", "runtime-tokio", "uuid", "tls-native-tls"] }
```

1. Usá la [migración común](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/migrations/0001_wsaa.sql) una vez y el [procedimiento de permisos](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/README.es.md). El propietario del esquema queda separado del rol de ejecución. Confirmá el alcance, la generación de clave y el permiso para el representado antes de activar el acceso.
2. Pasá el `PgPool` del rol de ejecución, conectado al primario, con Tokio, E/S y temporizadores habilitados. Si tu pool existente usa otro rol, creá uno específico y reutilizalo. Para TCP, configurá [`PgSslMode::VerifyFull`](https://docs.rs/sqlx/0.9.1/sqlx/postgres/enum.PgSslMode.html) y una raíz confiable. El adaptador no controla la creación del pool. Deshabilitá el [registro de sentencias](https://docs.rs/sqlx/0.9.1/sqlx/postgres/struct.PgConnectOptions.html#method.disable_statement_logging) al crearlo y evitá que el servidor registre valores enlazados.
3. Armá `Representation` desde un registro de confianza. Los UUID representan al actor y a la parte representada. La CUIT se contrasta localmente. El [ejemplo ejecutable](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-sqlx/src/lib.rs) muestra cómo obtener `Arc<dyn TicketStore>` y usarlo con [tickets compartidos](https://github.com/yhibo/arca-rs/blob/main/docs/replicas.md). La clave de cifrado se administra fuera de PostgreSQL.

Cada operación aplica un plazo total de cinco segundos y vuelve a comprobar los permisos. El adaptador distingue la ausencia de un registro, una carrera perdida, un rechazo y un fallo de almacenamiento. Un error de confirmación puede dejar el resultado incierto. No inicies sesión por otra vía cuando el almacén no esté disponible. La numeración fiscal se gestiona por separado.

## Antes del despliegue

`SqlxTicketStore::new` devuelve `ConfigError` si falta algún UUID o si la configuración de red permite conexiones sin verificar. Para un socket Unix usá una ruta absoluta en un directorio privado. Usá un pool dedicado con configuración inmutable y sin conexiones preexistentes de otros roles. Elegí un primario con escrituras habilitadas. Un proxy que termina TLS debe cifrar también la conexión a PostgreSQL. Un cambio de rol o el acceso directo a las tablas impiden operar.

Ante un cambio de primario, aislá el anterior, comprobá la posición de reproducción y abrí un pool nuevo. Leé el registro antes de decidir si hace falta renovar. Si se perdió WAL o se restauró una copia anterior, deshabilitá el alcance y seguí la [guía de recuperación](https://github.com/yhibo/arca-rs/blob/main/docs/replicas.md) antes de reanudar. Probá la caducidad, la rotación, la restauración y la capacidad con los límites de tu despliegue. No registres tickets, parámetros SQL, claves ni cadenas de conexión.

## Verificación

Ejecutá estas pruebas desde la raíz del [repositorio](https://github.com/yhibo/arca-rs).

```sh
cargo test --locked -p arca-rs-sqlx
cargo clippy --locked -p arca-rs-sqlx --all-targets -- -D warnings
cargo doc --locked -p arca-rs-sqlx --no-deps
cargo test --locked -p arca-rs-sqlx --lib -- --ignored --test-threads=1
```

La última orden requiere Unix, un usuario sin privilegios administrativos, OpenSSL 3 o posterior y `postgres`, `pg_ctl`, `initdb` y `pg_basebackup` de la misma versión en el PATH. Usa directorios privados temporales, datos sintéticos y una conexión TLS en loopback. Verifica permisos, rotación, carreras entre procesos, certificados, bloqueo y recuperación en una réplica tras perder la confirmación de una escritura. No requiere credenciales fiscales.

La prueba de contención usa un pool limitado a cuatro conexiones y 100 intentos de creación del mismo registro. Debe haber un único ganador. También se cancela una solicitud que espera conexión y se revocan permisos con conexiones ya abiertas. Esto comprueba la consistencia del adaptador. Para medir capacidad y tiempos, repetí la carga esperada con tu red, proxy, tamaño del pool y política de replicación.

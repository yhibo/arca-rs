# arca-rs-postgres

[English](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/README.md) | Español · [crates.io](https://crates.io/crates/arca-rs-postgres) · [docs.rs](https://docs.rs/arca-rs-postgres/)

Compartí tickets cifrados de WSAA entre procesos con un único servidor primario de PostgreSQL. Cada operación comprueba el permiso de representación vigente y la generación de la clave. El SDK se ocupa de autenticar, cifrar y renovar. Coordiná por separado la numeración y los reintentos de facturas.

## Instalación desde crates.io

Usá Rust 1.90 o posterior, Tokio con temporizadores, un pool exclusivo de PostgreSQL y un registro confiable de identidades de aplicación y CUIT representados. La feature predeterminada `deadpool` incluye el driver.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false }
arca-rs-postgres = "0.2.0"
deadpool-postgres = "0.15"
```

Si ya usás SQLx, instalá [`arca-rs-sqlx`](https://crates.io/crates/arca-rs-sqlx). Reutiliza `Representation` y `MIGRATION` con `deadpool` desactivado.

## Preparar la base

1. Ejecutá [la migración](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-postgres/migrations/0001_wsaa.sql) una sola vez dentro de una transacción con un rol propietario dedicado sin inicio de sesión, por ejemplo con `SET LOCAL ROLE`. La crate exporta el mismo texto en `MIGRATION`. Usá permisos predeterminados restrictivos y un primario con escritura. Mantené las migraciones fuera del procesamiento de solicitudes.
2. Otorgale al usuario de servicio solo el uso del esquema y la ejecución de las funciones operativas. Reservá para la administración el acceso a tablas, la creación de esquemas, la gestión de roles y la rotación. Las funciones comprueban `SESSION_USER`. Separá los usuarios de base entre despliegues que no confían entre sí.

```sql
GRANT USAGE ON SCHEMA arca_wsaa TO app_worker;
GRANT EXECUTE ON FUNCTION arca_wsaa.authorized,
    arca_wsaa.read_ticket, arca_wsaa.compare_exchange TO app_worker;
```

3. A cada identidad de la aplicación y CUIT representado le corresponde un UUID privado e inmutable del directorio de identidades. Verificá la asociación oficial antes de dar acceso. Vinculá estos ID, el CUIT y la generación en código confiable del servidor. Nunca los tomes directamente de los parámetros de una solicitud. Si varias identidades comparten usuario de base, la aplicación debe garantizar esa correspondencia.
4. Registrá una sola vez la clave opaca `TicketScope::storage_key()` por ambiente, certificado firmante y servicio lógico de WSAA. Una herramienta administrativa puede capturarla en `TicketStore::authorize` y devolver `Denied`. La [implementación del SDK](https://github.com/yhibo/arca-rs/blob/v0.2.0/src/auth/shared.rs) especifica cómo se calcula. Al agregar otro representado, conservá la misma fila. Pasá los parámetros de cada sentencia por separado dentro de una transacción. La primera y la tercera reciben la clave de ámbito y la generación. La segunda recibe la clave y ambos UUID. Empezá con la generación 1.

```sql
INSERT INTO arca_wsaa.scopes (scope_key, generation) VALUES ($1, $2);
INSERT INTO arca_wsaa.grants (scope_key, login_role, principal_id, represented_id)
    VALUES ($1, 'app_worker', $2, $3);
UPDATE arca_wsaa.scopes SET enabled = true
    WHERE scope_key = $1 AND generation = $2;
```

## Vincular el cliente

Creá un pool autenticado y exclusivo del primario con `deadpool_postgres::Manager`. Para conexiones de red, exigí TLS con verificación de certificado y nombre de servidor. La aplicación controla el pool y su conector. Usá conexiones dedicadas con límites de tiempo en el servidor. Desactivá el registro de los valores de parámetros tanto en la base como en el controlador.

```rust
use std::{num::NonZeroU32, sync::Arc};
use arca_rs::{Client, Credentials, Error, auth::TICKET_KEY_BYTES};
use arca_rs_postgres::{Pool, PostgresTicketStore, Representation};

fn replica(pool: Pool, grant: Representation, generation: NonZeroU32,
           credentials: Credentials, key: &[u8; TICKET_KEY_BYTES]) -> Result<Client, Error> {
    let builder = Client::builder().identity(grant.cuit.clone(), credentials);
    let store = PostgresTicketStore::new(pool, grant, generation);
    builder.shared_tickets(Arc::new(store), key).build()
}
```

El ejemplo usa homologación. Para producción, separá permisos, credenciales, claves de cifrado y pools. Activá `production` en el SDK y seleccioná ese ambiente en el constructor solo en despliegues autorizados. Cargá una clave aleatoria exclusiva de 32 bytes desde un gestor de secretos y borrá el búfer de origen después de construir el cliente.

## Fallos y rotación

Cada operación usa una transacción breve en nivel de aislamiento read committed con bloqueos compartidos sobre el ámbito y el permiso. El adaptador limita a un segundo la espera de bloqueos, a tres cada sentencia y a cinco la llamada completa, incluida la obtención de conexión y la confirmación. Las solicitudes a WSAA se hacen fuera de las transacciones.

- `Denied` indica que el CUIT, el usuario, el permiso, la habilitación o la generación no coinciden. La revocación afecta las próximas llamadas, incluso si hay un ticket en memoria.
- `Unavailable` incluye fallos al confirmar o respuestas perdidas. Revisá el estado persistido antes de recuperar. Un intercambio condicional que devuelve `false` indica que ganó otro valor.
- `InvalidRecord` requiere investigación. Nunca borres, venzas ni reproduzcas filas. Evitá iniciar sesiones independientes como alternativa. Consultá la [guía de recuperación y límites de las claves](https://github.com/yhibo/arca-rs/blob/main/docs/replicas.md).

Frená la entrada de trabajo, esperá a que terminen las tareas, deshabilitá los ámbitos afectados y resolvé las reservas pendientes. Una vez vencidos los tickets y las esperas obligatorias, ejecutá `SELECT arca_wsaa.retire_generation($1, $2)` como propietario con el ámbito y la generación anterior. La función archiva la fila cifrada si existe y aumenta la generación en la misma transacción. El ámbito queda deshabilitado. Revisá los permisos, reconstruí todos los clientes con una clave nueva y la generación devuelta, y recién entonces rehabilitá el ámbito. Un certificado nuevo requiere otro ámbito.

## Verificar

Ejecutá estas pruebas desde la raíz del [repositorio](https://github.com/yhibo/arca-rs).

```sh
cargo test -p arca-rs-postgres
PATH="$(pg_config --bindir):$PATH" cargo test -p arca-rs-postgres --lib -- --ignored
```

El segundo comando es optativo. Requiere herramientas de servidor PostgreSQL en Unix y un usuario sin privilegios de root. Crea un clúster privado y temporal con un socket Unix, sin TCP, credenciales reales ni tráfico hacia ARCA. Las pruebas cubren concurrencia, cambios de permisos, fallos de confirmación, bloqueos, límites de registros y rotación. Un fallo simulado de confirmación no reproduce todas las posibles particiones de red.

[PostgreSQL locks](https://www.postgresql.org/docs/current/explicit-locking.html#LOCKING-ROWS) · [SECURITY DEFINER](https://www.postgresql.org/docs/current/sql-createfunction.html#SQL-CREATEFUNCTION-SECURITY) · [ON CONFLICT](https://www.postgresql.org/docs/current/sql-insert.html) · [tokio-postgres](https://docs.rs/tokio-postgres/0.7.19/tokio_postgres/) · [deadpool-postgres](https://docs.rs/deadpool-postgres/0.15.0/deadpool_postgres/)

MIT OR Apache-2.0.

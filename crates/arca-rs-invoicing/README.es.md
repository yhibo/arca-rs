# arca-rs-invoicing

[English](README.md) | Español

Validá un borrador, revisá los totales exactos y prepará una solicitud tipada `FECAESolicitar` para WSFEv1. Podés armar facturas comunes A, B y C y notas de crédito o débito vinculadas, para bienes, servicios y operaciones mixtas. Todo se ejecuta localmente y sin credenciales. Tu aplicación controla la numeración, el envío y la conciliación.

## Instalación desde el workspace

Usá Rust 1.90 o posterior y los [requisitos de compilación del SDK](https://github.com/yhibo/arca-rs/blob/main/CONTRIBUTING.md#prepare-a-checkout), incluido OpenSSL. Apuntá ambas dependencias a la misma copia del repositorio para que coincidan los tipos de Rust. Este paquete no tiene features de Cargo.

```toml
[dependencies]
arca-rs = { path = "../arca-rs", default-features = false }
arca-rs-invoicing = { path = "../arca-rs/crates/arca-rs-invoicing" }
```

## Prepará un borrador

Los identificadores, las fechas y el número reservado del ejemplo son ilustrativos.

```rust
use arca_rs::invoice::Buyer;
use arca_rs_invoicing::{Concept, Currency, Draft, Line, Recipient, Treatment, VatRate, Voucher};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let issuer = "30000000007".parse()?;
    let customer = Buyer::dni(12_345_678)?;
    let lines = [Line::new("100.00".parse()?, Treatment::Taxed(VatRate::Percent21))];
    let draft = Draft {
        issuer: &issuer,
        recipient: Recipient::Consumer(&customer),
        voucher: Voucher::InvoiceB,
        point_of_sale: 1,
        issue_date: "20261210",
        concept: Concept::Goods,
        currency: Currency::Pesos,
        lines: &lines,
        taxes: &[],
        associated: None,
    };
    let validated = draft.validate()?;
    assert_eq!(validated.totals().total.cents(), 12_100);
    let request = validated.request(42, "20261210")?;
    assert!(request.fe_cae_req.is_some());
    Ok(())
}
```

Si falla la validación, revisá `Error.field` y `Error.rule`. Ninguno incluye datos del cliente. La solicitud, los campos individuales y el texto de `Amount` sí contienen datos sensibles.

## Cálculos y validaciones

- **Importes.** Pasá decimales exactos sin signo, con hasta 13 dígitos enteros y 2 decimales. Usá `Amount::from_cents` para centavos y `times` para cantidades enteras. Ingresá los importes de cada renglón antes del IVA. El saldo debe ser positivo después del descuento en importe. Las tasas se expresan en puntos básicos, de modo que 150 equivale a 1,50 %.
- **IVA.** El cálculo agrupa las bases con descuento por alícuota y redondea una vez por grupo al centavo más cercano. En caso de empate, elige el centavo par. Distinguí alícuota cero, exento y no gravado. Para C, usá `Treatment::ClassC` en todos los renglones. Cargá los demás tributos porcentuales en `taxes` con sus propias bases. Omití los que redondeen a cero.
- **Receptor.** Para A, usá `Recipient::Taxpayer` con CUIT y una condición de IVA compatible. Para B y C también podés indicar un consumidor final identificado. Verificá por separado la habilitación, los catálogos y la inscripción vigente.
- **Fechas.** Usá `AAAAMMDD` con fecha de Argentina. Para bienes, la emisión debe estar dentro de los cinco días anteriores o posteriores a la presentación y en el mismo mes. Para servicios y operaciones mixtas, el margen es de diez días en cada dirección. Informá además el período de servicio y un vencimiento de pago igual o posterior a la emisión.
- **Notas.** Indicá un período o una lista no vacía de comprobantes sin repetir, del mismo emisor, clase y moneda. Este flujo admite originales con fecha anterior o igual a la de la nota. Confirmá el receptor, los saldos y demás datos del original en tus registros.
- **Cotizaciones.** `Pesos` usa 1. Para facturas en moneda extranjera que se cancelan en otra moneda, pasá una cotización positiva de hasta 4 enteros y 6 decimales en `Currency::Foreign`. Para el pago en la misma moneda extranjera, `SameForeignCurrency` envía `CanMisMonExt=S` y omite la cotización según la regla 10038. Verificá por separado el valor oficial y el día hábil que corresponde.

Usá un cliente que represente al mismo emisor. Consultá la última fecha y numeración autorizadas, reservá el número siguiente bajo un bloqueo por ambiente, emisor, punto de venta y tipo de comprobante y guardá la solicitud antes del envío. Si el resultado es incierto, conciliá la operación antes de considerar otro envío. Este paquete no transmite solicitudes, reintenta escrituras ni confirma aprobaciones.

## Coordiná los flujos locales

- **Catálogos.** Creá un `catalog::Snapshot` a partir de respuestas autorizadas de puntos de venta o actividades. Indicá el instante de consulta con un reloj monotónico, la vigencia y si el listado está completo. `Scope` incluye ambiente, emisor, identidad autorizada y revisión del permiso. Volvé a comprobar el permiso antes de consultar. Un listado parcial, de otro ámbito, vencido o invalidado no permite afirmar que falta un dato. Revisá modalidad, bloqueo y fecha de baja del punto.
- **Campos adicionales.** `Validated::with_buyers` comprueba los identificadores fiscales y exige que el receptor tenga una de las participaciones más altas y que sumen exactamente 100 % para bienes. `with_optional_fields` admite campos comunes sin repetir, de una lista de códigos permitidos que aportás vos. Verificá las reglas de cada régimen por separado. `with_activities` requiere actividades vigentes del emisor. Usá un único grupo ordinario. El catálogo no identifica cuándo corresponde un remito sectorial.
- **Lotes.** Obtené `batch::Limit` de la última respuesta de `FECompTotXRequest`. `Batch::plan` recibe el ámbito actual, el límite, la fecha de presentación y una secuencia ordenada de números reservados con sus borradores validados. Divide el lote al llegar al límite o cambiar de serie. `review` conserva las aprobaciones que coinciden y distingue rechazos explícitos de posiciones sin resolver. Guardá la respuesta completa y conciliá cada resultado incierto con `FECompConsultar`.
- **CAEA por contingencia.** `caea::Period` prepara la consulta o solicitud de una quincena. Vinculá el código recibido al ámbito original. Usá un único `Journal` bajo un bloqueo de tu aplicación por punto específico, emisor y período. Indicá la fecha y hora reales de generación del mismo día. El control local admite informes desde el segundo día hasta el vencimiento informado o el octavo día posterior al cierre, lo que ocurra primero. Informá un punto sin movimiento solo después del cierre y tras comprobar todo su historial.

El registro reside en memoria. Evita informes de uso y de falta de movimiento contradictorios en la misma instancia. Persistí cada operación por separado y reconstruí el historial antes de retomar el trabajo después de un reinicio. La biblioteca desconoce las operaciones de otros procesos y no garantiza la entrega. Un registro pendiente exige conciliación.

Para receptores sin identificar, remitos sectoriales, opcionales vinculados de alquileres o seguros, tributos fijos y otros regímenes especiales, usá el [contrato de WSFEv1](https://docs.rs/arca-rs/latest/arca_rs/services/wsfev1/). Los controles locales cubren una parte de las reglas de ARCA. Consultá los [artículos 4 a 6 de la RG 5782/2025](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5782%7Co%3A9%7Ca%3A2025%7Cf%3A28%2F10%2F2025) para los plazos y puntos específicos de CAEA.

## Verificación

Ejecutá `cargo test --locked -p arca-rs-invoicing` desde la raíz del workspace. Las pruebas cubren campos tipados, el cálculo público con varias alícuotas, empates de redondeo, desbordamientos, márgenes de fechas y asociaciones inválidas. Usan únicamente datos públicos o ficticios.

Fuentes consultadas el 14 de diciembre de 2026. El [manual de WSFEv1 v4.8](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf) detalla las reglas de solicitud, el redondeo y las condiciones de IVA por clase. La [tabla de códigos de IVA](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf) de ARCA enumera las alícuotas.

Podés elegir entre las licencias [MIT](LICENSE-MIT) y [Apache-2.0](LICENSE-APACHE).

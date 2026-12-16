# arca-rs-invoicing

[English](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/README.md) | Español · [crates.io](https://crates.io/crates/arca-rs-invoicing) · [docs.rs](https://docs.rs/arca-rs-invoicing/)

Validá un borrador, revisá los totales exactos y prepará una solicitud tipada `FECAESolicitar` para WSFEv1. Podés armar facturas comunes A, B y C y notas de crédito o débito vinculadas, para bienes, servicios y operaciones mixtas. Todo se ejecuta localmente y sin credenciales. Tu aplicación controla la numeración, el envío y la conciliación.

## Instalación desde crates.io

Usá Rust 1.90 o posterior. La configuración predeterminada incluye WSFEv1 y usa el proveedor criptográfico en Rust puro del SDK. No requiere OpenSSL ni compilador de C. Agregá `features = ["specialized"]` a `arca-rs-invoicing` para activar la familia `invoicing` del SDK.

```toml
[dependencies]
arca-rs = { version = "0.2.0", default-features = false }
arca-rs-invoicing = "0.2.0"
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

## Cotejá una cotización con fecha

Para una cotización explícita, empezá con `validated.quote_plan(&scope, submitted, closed, &currencies)?`. Aportá una respuesta autorizada `FeParamGetTiposMonedasResponse`, la fecha de presentación en Argentina y todos los cierres cambiarios de días de semana en `AAAAMMDD`. El plan busca el día hábil anterior a la fecha más temprana entre emisión y presentación, descontando fines de semana y esos cierres. Para CAEA usá la fecha de emisión. Revisá aparte el calendario cambiario y la [RG 5616, art. 2](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5616%7Co%3A9%7Ca%3A2024%7Cf%3A17%2F12%2F2024).

Enviá `plan.request(&scope)?` con tu cliente autorizado. Pasá la respuesta tipada a `plan.confirm(&scope, verified_rate, &reply)?`. El servicio es orientativo. Indicá la cotización verificada de forma independiente como decimal exacto. Si coincide, se incorpora al pago en la misma moneda sin cambiar `CanMisMonExt=S`. Para pagos en otra moneda, usá este control opcional solo si la cotización pactada debe coincidir con la de referencia. Un cambio de fecha de corte, un rechazo, otra moneda o una fecha ausente impiden completar la verificación. Conservá la respuesta y revisá los eventos. Consultá los [ejemplos con fecha](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/workflows.rs) y [WSFEv1 4.8, págs. 46 y 119–122](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=119).

## Coordiná los flujos locales

- **Catálogos.** Creá un `catalog::Snapshot` a partir de respuestas autorizadas de puntos de venta o actividades. Indicá el instante de consulta con un reloj monotónico, la vigencia y si el listado está completo. `Scope` incluye ambiente, emisor, identidad autorizada y revisión del permiso. Volvé a comprobar el permiso antes de consultar. Un listado parcial, de otro ámbito, vencido o invalidado no permite afirmar que falta un dato. Revisá modalidad, bloqueo y fecha de baja del punto.
- **Puntos de venta.** Para cotejar dos listados completos, usá `Snapshot::points` para WSFE y `Snapshot::point_export` para las filas normalizadas de una exportación autorizada. `compare_points` recorre ambos índices ordenados una sola vez y separa diferencias, faltantes, bajas, bloqueos y datos desconocidos. Una respuesta de WSFE vacía deja la cobertura incompleta. Una coincidencia no habilita la emisión. Seguí la [guía de alta y permisos](https://github.com/yhibo/arca-rs/blob/main/docs/enrollment.es.md).
- **Campos adicionales.** `Validated::with_buyers` comprueba los identificadores fiscales y exige que el receptor tenga una de las participaciones más altas y que sumen exactamente 100 % para bienes. `with_optional_fields` admite campos comunes sin repetir, de una lista de códigos permitidos que aportás vos. Verificá las reglas de cada régimen por separado. `with_activities` requiere actividades vigentes del emisor. Usá un único grupo ordinario. El catálogo no identifica cuándo corresponde un remito sectorial.
- **Lotes.** Obtené `batch::Limit` de la última respuesta de `FECompTotXRequest`. `Batch::plan` recibe el ámbito actual, el límite, la fecha de presentación y una secuencia ordenada de números reservados con sus borradores validados. Divide el lote al llegar al límite o cambiar de serie. `review` conserva la secuencia de aprobaciones confirmadas y el primer rechazo explícito. Las posiciones posteriores quedan sin resolver. Con errores generales o una cabecera parcial contradictoria, conciliá el lote completo. Guardá la respuesta completa y conciliá cada resultado incierto con `FECompConsultar`.
- **CAEA por contingencia.** `caea::Period` prepara la consulta o solicitud de una quincena. Vinculá el código recibido al ámbito original. Usá un único `Journal` bajo un bloqueo de tu aplicación por punto específico, emisor y período. Indicá la fecha y hora reales de generación del mismo día. El control local admite informes desde el segundo día hasta el vencimiento informado o el octavo día posterior al cierre, lo que ocurra primero. Informá un punto sin movimiento solo después del cierre y tras comprobar todo su historial.

El registro reside en memoria. Evita informes de uso y de falta de movimiento contradictorios en la misma instancia. Persistí cada operación por separado y reconstruí el historial antes de retomar el trabajo después de un reinicio. La biblioteca desconoce las operaciones de otros procesos y no garantiza la entrega. Un registro pendiente exige conciliación.

Para receptores sin identificar, remitos sectoriales, tributos fijos y otros regímenes especiales, usá el [contrato de WSFEv1](https://docs.rs/arca-rs/latest/arca_rs/services/wsfev1/). Los controles locales cubren una parte de las reglas de ARCA. Consultá los [artículos 4 a 6 de la RG 5782/2025](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5782%7Co%3A9%7Ca%3A2025%7Cf%3A28%2F10%2F2025) para los plazos y puntos específicos de CAEA.

Usá `with_catalog_options` para cruzar los opcionales permitidos con los vigentes al emitir. La regla 10169 de WSFE reserva los IDs 22, 27, 2101 y 2102 para MiPyME. Para CAEA, `Period::containing` y `following` resuelven los cambios de mes. `Journal::advance` abre una sola vez la siguiente quincena activa y deja disponibles los pendientes anteriores. Revisá ambas con `reporting`. Para conciliar una declaración sin movimiento pendiente con `recover_unused` hace falta una coincidencia única de punto y CAEA.

## Compradores y grupos de opcionales

`with_registered_buyers` coteja los porcentajes con el estado de IVA vigente que aportás para cada comprador. Devolvé `None` cuando falte evidencia de inscripción activa. Para A, el control exige al menos un inscripto en IVA o Monotributo y compara la condición del receptor con la del borrador.

Para alquiler de vivienda B/C, `with_residential_rental` vincula cada CUIT con el nombre del locador. La facturación por intermediario exige al menos un propietario. En la directa, indicá solo a los copropietarios distintos del emisor. Para seguros de caución A/B, `with_surety` acepta entre 1 y 3000 pares de póliza y endoso de hasta 30 caracteres alfanuméricos ASCII. Acreditá la inscripción del emisor y la habilitación SEGWS de su punto por separado.

Cada grupo requiere una respuesta vigente de `FEParamGetTiposOpcional` y se usa por separado. Para CAE consultá las reglas 10054, 10123–10150 y 10273–10282 de [WSFEv1 4.8](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=58) y los [ejemplos sintéticos](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/workflows.rs).

### Alcance de CAEA

Para facturas y notas B de alquiler de vivienda, pasá el borrador validado con `with_residential_rental` a `Journal::prepare_usage`. El informe conserva el modo (17) y cada par de CUIT y nombre (1801/1802) en orden. Verificá en el padrón a cada locador y comprobá que el punto esté habilitado para CAEA. Usá una sola resolución por comprobante (813).

El diario rechaza el grupo `Compradores` incluso con inscripciones verificadas (1432), cualquier opcional en comprobantes comunes C (1426) y la caución de puntos SEGWS (1444 y 10279). El rechazo deja el diario intacto. El receptor individual sigue identificado. Revisá [los controles de modalidad](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=145) y [las pruebas locales](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/workflows/caea_extras.rs).

**Límite del manual.** El SDK sigue las [reglas específicas de alquiler B 1517–1526](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=154), incorporadas en la versión 4.3. La [tabla general 1100–1101](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf#page=164) todavía indica un único ID 2 sin repetición. Confirmá la aceptación del régimen en homologación, especialmente con varios locadores. Los ensayos locales verifican la preparación y el cotejo de la solicitud.

## Resolver respuestas inciertas

Tras `Batch::review`, inspeccioná `outcome.decision()` por posición. Si perdiste la respuesta, usá el número reservado en `batch.lookup(&scope, number)?`. Esta operación arma una consulta de lectura. Conservá cada solicitud y su respuesta vinculadas al mismo emisor, ambiente y permiso. Algunas respuestas omiten los datos del emisor o la clave del comprobante.

```rust
use arca_rs::services::wsfev1::FeCompConsultarResponse;
use arca_rs_invoicing::{Decision, batch::Batch, catalog::Scope};

fn classify(batch: &Batch, scope: &Scope, number: u32,
            reply: &FeCompConsultarResponse) -> Decision {
    batch.recovery_status(scope, number, reply)
}
```

`Approved` y `Observed` permiten recuperar la autorización con `recover`. Revisá las observaciones originales. `Rejected` exige un rechazo explícito de la presentación. `Conflict` indica que apareció un registro autorizado para la misma clave con datos distintos. Cotejá también el orden de listas, los opcionales y la representación decimal. `Pending` incluye faltantes, errores globales o una clave diferente. Ningún estado implica reenvío automático.

En MTXCA, WSCT, WSFEX y la emisión MiPyME usá `decision` y `recovery_status`. Cuando MTXCA o WSCT devuelven `O`, el control requiere una autorización correlacionada y observaciones. Un rechazo sin clave solo puede interpretarse con la respuesta de esa misma llamada. Para CAEA, `Journal::usage_decision` clasifica el acuse. `usage_lookup` y `recover_usage` permiten confirmar el informe comparando el detalle conservado en memoria, el código y el fin de vigencia. [FECompConsultar](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf) no devuelve la hora de generación local. Conservá esa hora aparte.

## Comprobantes especiales y archivo

Para notas A/B/C, `validated.check_originals(&scope, &replies)?` contrasta las referencias explícitas con las consultas CAE en el mismo orden. Para una nota A/B actual con uno o varios originales, `regime.check_note(&scope, &catalog, &request, &replies)?` coteja los códigos habilitados y el vínculo con factura, nota, recibo, cuenta de venta o liquidación según la regla 10040. Este último control excluye los originales anteriores a diciembre de 2025. Acreditá el saldo, la habilitación, la leyenda y los requisitos sectoriales por separado.

`regimes::Regime::wsfe_code` coteja la variante A/B elegida contra el catálogo tipado desde el 01/12/2025. `legend` devuelve la leyenda de la RG 5762 para el encabezado. Los códigos de impresión 058 y 059 quedan fuera de la regla 10007 de WSFEv1. Este flujo solo clasifica. La habilitación, las retenciones y la emisión especial se resuelven aparte. La [RG 5762, arts. 10, 21 y 27–32](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5762%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) y la [RG 5764, arts. 1 y 7](https://biblioteca.arca.gob.ar/search/query/norma.aspx?p=t%3ARAG%7Cn%3A5764%7Co%3A9%7Ca%3A2025%7Cf%3A24%2F09%2F2025) distinguen los códigos electrónicos de los impresos.

Los [ejemplos de archivo](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/regimes.rs) usan `regimes::Reprint::from_archive` para los comprobantes electrónicos 051–054. Proporcioná la fecha de emisión original, la clase verificada y el documento aprobado desde almacenamiento protegido. `as_bytes` devuelve una referencia al original intacto, sin cliente emisor, credenciales ni reserva de numeración. Verificá en tu aplicación la aprobación, integridad y permisos del archivo.

## Facturas con detalle, de exportación y de turismo

Activá `specialized` para validar los registros tipados de cada servicio en forma local. Pasá la fecha real de presentación en Argentina y un `catalog::Scope` vigente. Los [ejemplos con datos ficticios](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/specialized.rs) incluyen solicitudes y respuestas completas para cada flujo.

- **[MTXCA 0.25.9](https://www.arca.gob.ar/fe/ayuda/documentos/wsmtxca-RG-2904.pdf)**. Usá `specialized::mtxca::prepare` para una factura A o B con renglones gravados y fechas `AAAA-MM-DD`. En A, ingresá precios unitarios sin IVA. En B, incluí el IVA. El control abarca el dígito verificador de GTIN de 8, 12 y 13 cifras, unidades por envase, cantidades, bonificaciones, IVA y subtotales. Usá `adjustment` para una nota de ajuste exclusivo de IVA vinculada a una factura. Para informar el uso de un CAEA confirmado, pasá la fecha y hora local de generación del mismo día a `report` o `report_adjustment`. Verificá aparte la inscripción, las unidades permitidas, el punto, el titular del CAEA y su historial. Antes de probar con ARCA, revisá las [diferencias del contrato MTXCA](https://github.com/yhibo/arca-rs/blob/main/docs/sources.md#contract-differences).
- **[WSFEXv1 3.1.1](https://www.arca.gob.ar/ws/documentacion/manuales/WSFEX-Manualparaeldesarrollador_V3.1.1_ARCA.pdf)**. Reservá el identificador de solicitud y el número del comprobante. Usá `specialized::export::prepare` con fechas `AAAAMMDD` para una factura E (19) o una nota (20 o 21) vinculada a una sola factura aprobada en la misma moneda. Ejecutá `check_destinations` con un catálogo de países vigente. Verificá por separado la inscripción como exportador, los permisos, las condiciones de venta y las cotizaciones oficiales. Las unidades especiales, los opcionales sectoriales y los remitos requieren el contrato directo.
- **[WSCT 1.6.4](https://www.arca.gob.ar/ws/documentacion/manuales/Manual_Desarrollador_WSCT_v1.6.4.pdf)**. Usá `specialized::tourism::prepare` para una factura T (195) con fechas `AAAA-MM-DD`. Aportá la habilitación verificada del prestador para la relación 1 o 5, el catálogo de países vigente y las condiciones admitidas para turistas no residentes. El reintegro negativo incluye solo el IVA del alojamiento con códigos 1 y 2. El excedente con código 5 queda afuera. Verificá aparte los comprobantes de pago. El flujo excluye los instrumentos de pago y las operaciones entre agencias.

Para una nota T (196/197), pasá el borrador sin asociados a `tourism::prepare_note` junto con el plan de la factura original, su consulta autorizada y el catálogo de tipos. Se agrega el vínculo tras cotejar el turista, las fechas, el país y la moneda. Una nota solo por excedentes puede omitir el reintegro. El flujo local deriva a revisión los créditos mayores al original. La regla 807 de [WSCT](https://www.arca.gob.ar/ws/documentacion/manuales/Manual_Desarrollador_WSCT_v1.6.4.pdf#page=44) es una observación. Verificá aparte los ajustes previos.

`specialized::line_total` acepta hasta 12 enteros y 6 decimales por cantidad, precio y bonificación en importe. Redondea al centavo más cercano después de restar la bonificación y elige el par en caso de empate. Los flujos exigen importes exactos al centavo aun cuando el servicio acepte tolerancias.

Accedé a la solicitud con `prepared.request(&scope)`. Resguardá la solicitud y la respuesta completa con las observaciones. Comprobá el resultado directo con `approval` o la recepción del informe de CAEA con `acknowledgment`. Ante una duda, usá `lookup` para preparar la consulta del comprobante original. Pasá la respuesta obtenida por separado a `recover`. Un campo ausente o distinto, incluso un cambio en la representación decimal de un ítem, puede dejar el resultado sin resolver. Conciliá esos casos manualmente. Esta biblioteca no envía ni reintenta solicitudes.

Para controles adicionales, usá `check_units` con el catálogo vigente de unidades MTXCA, `check_document_type` con los documentos WSCT y `check_language` con los idiomas de exportación. Con `permit_checks` consultá cada permiso de embarque y destino WSFEX. Llamá a `confirm_permit` solo con la respuesta a esa solicitud exacta. ARCA devuelve el estado sin repetir el permiso ni el destino. Revisá la evidencia ausente, rechazada o ambigua.

## Factura de crédito electrónica MiPyME

Activá `specialized` e importá `arca_rs_invoicing::specialized::credit`. Los [ejemplos locales](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/credit.rs) recorren el circuito del vendedor, el comprador y dos intermediarios distintos. No se probaron cambios de cuenta ni operaciones de circulación contra ARCA.

1. **Verificá quién puede operar.** Construí `Evidence::new` con el `Scope` vigente, el `Role` confirmado, la fecha de Argentina en `AAAA-MM-DD`, el instante del control más antiguo y una vigencia limitada por el primer vencimiento. Verificá por separado la representación, las partes, la inscripción, la actividad alcanzada, el domicilio fiscal electrónico y los plazos legales. Usá evidencia propia de cada operación y renovala si cambia algún requisito. `plan.request(&scope, today)` controla la fecha, la vigencia y el ámbito antes de entregar la solicitud.
2. **Consultá el umbral del comprador.** `Evidence::threshold` prepara `consultarMontoObligadoRecepcion` para ese receptor y fecha de emisión. `obligation` compara el total exacto en pesos con el mínimo inclusivo informado. Guardá la consulta junto con su respuesta porque el servicio no devuelve el receptor ni la fecha consultados. Los datos ausentes, contradictorios u observados dejan el caso sin resolver.
3. **Prepará la solicitud de WSFEv1.** Pasá a `invoice` un borrador común A, B o C validado, la respuesta original del umbral, el número reservado e `InvoiceTerms`. Este flujo admite un comprador identificado y operaciones locales en pesos. Verificá que la CBU esté vigente y pertenezca al emisor. La biblioteca coteja el titular aportado con el emisor y controla los 22 dígitos, incluidos ambos verificadores. Incluí todos los remitos tipo 91 confirmados y libres de asociaciones que correspondan a las mismas partes. Elegí ADC o SCA. Las fechas de WSFE usan `AAAAMMDD`. Usá `lookup` y `recover` para cotejar el CAE devuelto con la solicitud. Resguardá la respuesta completa.
4. **Consultá el registro.** `vouchers` y `accounts` parten de la contraparte y un rango de emisión en fechas ISO. Pasá cada respuesta a `page` y continuá con el plan `next` solo si está presente. Mantené los filtros y controlá los duplicados entre páginas. Revisá listas ausentes, observaciones o paginado ambiguo. Los resúmenes omiten algunos datos de identificación. Usá `account` y `recover` para cotejar la factura completa y ambas partes antes de actuar. Compará el código de cuenta recuperado con el resumen elegido. Usá `delivery_notes` para la consulta separada de remitos.
5. **Elegí una acción.** El emisor puede cambiar el canal de una cuenta modificable o preparar una nota común de bienes contra una factura. Indicá la clase ordinaria de factura en la referencia de la nota. La biblioteca la convierte a la clase FCE correspondiente. Frente a una factura rechazada, solo se admite la anulación total por nota de crédito. El comprador puede rechazar la factura o una nota recibida con un motivo vigente y una justificación. `accept` cubre un saldo positivo verificado en pesos sin notas, ajustes, retenciones, pagos ni embargos. En SCA indica expresamente que se omite la CBU del comprador. Para los demás casos usá el contrato directo.
6. **Conciliá antes de continuar.** En una cuenta ADC aceptada con saldo pendiente, el comprador puede informar la cancelación total o el vendedor puede informar la factura a una cuenta registrada del agente de depósito colectivo. La primera acción puede impedir la otra. Persistí el estado, coordiná las decisiones bajo un bloqueo y volvé a consultar después de cada respuesta. `review` compara la clave y el resultado devueltos. Conservá las observaciones. Ante un corte, un resultado desconocido o una cuenta desactualizada, volvé a consultar. Nunca repitas automáticamente una escritura incierta.

**Intermediarios.** Tanto `consultarFacturasAceptadas` (SCA) como `consultarFacturasInformadas` (ADC) pueden pasar facturas disponibles a pendientes. Tratá la consulta como una escritura. Solo el operador correspondiente debe usar `receive_sca` o `confirm_agent` para un registro pendiente ya recuperado, de a uno. Verificá aparte el origen y la cuenta. Para rechazar, el agente necesita un motivo numérico vigente. Una confirmación aprobada de un rechazo significa que se registró ese rechazo. El SDK excluye `obtenerCuitsEmisores` porque falta la vinculación SOAP.

Fuentes consultadas el 14 de diciembre de 2026. Las reglas 10016 y 10151–10232 de [WSFEv1 4.8](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf), las secciones 2.4 y 3 de [WSFECRED 2.0.3](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECRED_v2.0.3.pdf) y los manuales de [WSFECREDSCA 1.3.0](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECREDSCA-1.3.0.pdf) y [WSFECREDAGENTE 1.1.0](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECREDAGENTE-1.1.0.pdf).

Las páginas de comprobantes y las cuentas completas verifican tipo de autorización, cotización y CBU del emisor cuando está presente. El [diseño de bloques del BCRA](https://www.bcra.gob.ar/archivos/Pdfs/Texord/t-snp-spd.pdf#page=4) y [SNP3016, pág. 23](https://web2.bcra.gob.ar/Pdfs/SistemasFinancierosYdePagos/SNP3016.pdf#page=23) definen controles independientes por módulo 10 con el ponderador 9713. Estos controles no acreditan registro, titularidad ni vigencia bancaria. La conciliación de remitos exige tipo 91 del mismo emisor incluso cuando las claves entregadas y recibidas coinciden.

**Cotejá los historiales.** Obtené respuestas nuevas de `account.history()` y `account.invoice_history()` en el mismo ámbito. Ejecutá `account.reconcile_histories(&cuenta, &factura)?` sobre el detalle recuperado. El último estado de cada historial y su fecha y hora deben coincidir una sola vez, independientemente del orden. Dentro de cada historial usá fechas locales o RFC 3339 con zona explícita, con hasta nueve decimales de segundo. Si el detalle cambió entre consultas, volvé a obtenerlo. Las coincidencias por sí solas no prueban qué operación causó el cambio ni que se hayan transferido fondos.

**Simulá el registro.** Las [pruebas de movimientos](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/credit/movements.rs) cubren tres escenarios independientes. En uno se informa la factura al agente de depósito colectivo. En otro se informa la cancelación total de la factura por el canal ADC. En el tercero se cambia a SCA antes de la aceptación y el operador confirma la recepción. Las pruebas cotejan lecturas sintéticas de apertura, aceptación y cancelación en pesos. Verifican los roles permitidos y las acciones incompatibles contra la cuenta actualizada. Tu aplicación debe cotejar los registros de intermediarios, coordinar las decisiones y conservar su propio libro de movimientos. Los ejemplos no inician transferencias bancarias.

## Verificación

Ejecutá `cargo test --locked -p arca-rs-invoicing --all-features` desde la raíz del workspace. Las pruebas cubren campos tipados, el cálculo público con varias alícuotas, empates de redondeo, desbordamientos, márgenes de fechas y asociaciones inválidas. Usan únicamente datos públicos o ficticios.

Fuentes consultadas el 14 de diciembre de 2026. El [manual de WSFEv1 v4.8](https://www.arca.gob.ar/ws/documentacion/manuales/manual-desarrollador-ARCA-COMPG.pdf) detalla las reglas de solicitud, el redondeo y las condiciones de IVA por clase. La [tabla de códigos de IVA](https://www.arca.gob.ar/iva/documentos/Libro-IVA-Digital-Tablas-del-Sistema.pdf) de ARCA enumera las alícuotas.

Podés elegir entre las licencias [MIT](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/LICENSE-MIT) y [Apache-2.0](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/LICENSE-APACHE).

## Recuperar el diario de CAEA

[`Grant::restore`](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/src/caea/replay.rs) reconstruye un diario completo sin transmitir nada. Mantené el archivo original y su recuento independiente bajo bloqueo exclusivo. No crees un diario nuevo al fallar la recuperación. Los [ejemplos de reinicio](https://github.com/yhibo/arca-rs/blob/main/crates/arca-rs-invoicing/tests/workflows/replay.rs) distinguen respuesta directa, consulta, falta de confirmación y traspaso de quincena.

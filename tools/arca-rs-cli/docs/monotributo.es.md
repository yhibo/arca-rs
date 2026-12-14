# Monotributo en la terminal

[English](monotributo.md) · [Facturación](invoices.es.md)

Consultá la [tabla publicada por ARCA](https://www.arca.gob.ar/monotributo/categorias.asp) y compará escenarios sin iniciar sesión. La herramienta trabaja con una copia local de los valores aplicables desde el **1 de agosto de 2026**. Los comandos `categories` y `simulate` trabajan sin perfil, padrón ni historial de facturas. No guardan datos ni presentan trámites.

```sh
arca monotributo categories
arca monotributo categories C
arca monotributo categories --full
arca monotributo simulate services 18000000 --area 40 --energy 4500 --rent 1200000
arca monotributo simulate goods 18000000 --area 40 --energy 4500 --rent 1200000 --unit-price 42000
```

Los dos ejemplos dan categoría **C**. El tope anual de ingresos de esa fila es $24.670.494,31. La cuota nacional mensual de referencia es $66.020,12 para servicios y $64.530,58 para bienes. `categories C` muestra el impuesto integrado y los aportes al SIPA y a la obra social individual.

## Consultar mi categoría

Usá `arca --profile Negocio monotributo current` o presioná `C` en el panel de monotributo para consultar la constancia del emisor. Requiere un perfil vinculado con acceso a `ws_sr_constancia_inscripcion`. Consultá con `--profile Pruebas` si tu perfil de homologación se llama así.

La consulta identifica categorías informadas de forma inequívoca con una inscripción activa. Si la evidencia es parcial, devuelve `unconfirmed`. Nunca infiere una baja ni usa tu facturación como sustituto del padrón. El período del padrón y la vigencia de la tabla son independientes. La CLI muestra la fila correspondiente y la siguiente cuando existen y la tabla está en período. Para inspeccionar los once desgloses completos sin conectarte usá `categories --full`.

## Qué ingresar

Usá números positivos o cero sin separadores de miles, con punto y hasta dos decimales. Los valores monetarios se expresan en pesos. Para una comparación anual, reuní los [parámetros que correspondan](https://www.arca.gob.ar/monotributo/ayuda/parametros.asp).

| Argumento | Campo JSON | Valor |
| --- | --- | --- |
| `services` o `goods` | `activity` | Servicios o venta de bienes muebles |
| Segundo argumento de `simulate` | `income` | Ingresos brutos de los últimos 12 meses |
| `--rent` | `rent` | Alquileres devengados en el año |
| `--area` | `area` | Superficie afectada en m², si corresponde |
| `--energy` | `energy` | Energía anual en kWh |
| `--unit-price` | `unit_price` | Precio del artículo más caro, positivo y solo en `goods` |

La superficie tiene excepciones por localidad y actividad. Verificá su aplicación antes de cargarla. Cuando un parámetro no corresponda, podés omitirlo y revisar la simulación parcial. La CLI no deduce exenciones ni anualiza períodos cortos.

Para evitar guardar cifras en el historial de la terminal, enviá un objeto JSON por entrada estándar. Usá campos de texto, sin CUIT ni identificadores. El límite es 4 KiB.

```json
{"activity":"goods","income":"18000000","rent":"1200000","area":"40","energy":"4500","unit_price":"42000"}
```

```sh
arca --json monotributo simulate - < escenario-privado.json
```

## Cómo leer el resultado

- `category` es la primera categoría que contiene todos los valores informados. Los topes son inclusivos. `income_margin` mide únicamente la diferencia con el límite anual de ingresos de esa fila.
- `partial` y `missing_parameters` señalan datos omitidos que podrían cambiar el resultado. Si algún dato supera la tabla, `exceeded` identifica los parámetros y tanto la categoría como la cuota quedan en `null`.
- `monthly_reference` usa la cuota nacional general. Las exenciones, los adherentes, los aportes particulares y los tributos locales pueden cambiar el importe. Esta comparación no determina una exclusión ni realiza la [recategorización](https://www.arca.gob.ar/monotributo/ayuda/recategorizacion.asp).
- El 31 de enero de 2027 es el último día que esta versión permite simular, según la fecha argentina. Es una fecha de revisión de la tabla dentro de la CLI. Fuera de ese período, `categories` conserva la consulta histórica con `in_period: false`. Verificá los valores oficiales antes de tomar decisiones.

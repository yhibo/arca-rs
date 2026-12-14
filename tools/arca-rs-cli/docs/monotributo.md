# Monotributo in the terminal

[Español](monotributo.es.md) · [Invoicing](invoices.md)

Explore the [ARCA category table](https://www.arca.gob.ar/monotributo/categorias.asp) and compare scenarios without signing in. The command uses a local snapshot of the values applicable from **August 1, 2026**. The `categories` and `simulate` commands do not access profiles, registries or invoice history. They save no inputs and file no declarations.

```sh
arca monotributo categories
arca monotributo categories C
arca monotributo categories --full
arca monotributo simulate services 18000000 --area 40 --energy 4500 --rent 1200000
arca monotributo simulate goods 18000000 --area 40 --energy 4500 --rent 1200000 --unit-price 42000
```

Both examples fit category **C**. Its annual gross revenue ceiling is ARS 24,670,494.31. The standard national monthly reference is ARS 66,020.12 for services and ARS 64,530.58 for goods. Use `categories C` to see the integrated tax, pension contribution and individual health contribution.

## Check my registered category

Use `arca --profile Negocio monotributo current` or press `C` in the monotributo panel to look up the issuer’s registration. The linked profile needs access to `ws_sr_constancia_inscripcion`. Select `--profile Pruebas` if that is the name of your homologation profile.

The command reports unambiguous category labels for an active registration. Incomplete evidence produces `unconfirmed`. It never infers deregistration or derives registration from invoiced amounts. The registry period and the local table’s validity are independent. The matching row and next category are shown when available during the reviewed period. Use `categories --full` for all eleven detailed rows offline.

## Inputs

Use unsigned numbers with a decimal point and at most two fractional digits. Omit thousands separators. Express amounts in Argentine pesos. Gather the [applicable parameters](https://www.arca.gob.ar/monotributo/ayuda/parametros.asp) for an annual comparison.

| Argument | JSON field | Meaning |
| --- | --- | --- |
| `services` or `goods` | `activity` | Services or sale of movable goods |
| Second argument to `simulate` | `income` | Gross revenue over the last 12 months |
| `--rent` | `rent` | Annual accrued rent |
| `--area` | `area` | Business floor area in m², where applicable |
| `--energy` | `energy` | Annual electricity use in kWh |
| `--unit-price` | `unit_price` | Highest single item price, positive and only for `goods` |

Area rules vary by location and activity. Check applicability first. You can omit a parameter that does not apply and review the partial result. The CLI does not infer exemptions or annualize short periods.

Keep figures out of shell history by passing a JSON object on standard input. Use string fields and omit taxpayer IDs. The limit is 4 KiB.

```json
{"activity":"goods","income":"18000000","rent":"1200000","area":"40","energy":"4500","unit_price":"42000"}
```

```sh
arca --json monotributo simulate - < private-scenario.json
```

## Reading the result

- `category` is the lowest category that accommodates all supplied values. Ceilings are inclusive. `income_margin` measures only the distance to the annual income limit for that row.
- `partial` and `missing_parameters` identify omitted values that could change the result. If any input exceeds the table, `exceeded` identifies the parameters and both category and monthly reference are `null`.
- `monthly_reference` uses the standard national amount. Exemptions, dependants, individual contributions and local taxes can change the amount. This comparison does not decide exclusion or file a [category change](https://www.arca.gob.ar/monotributo/ayuda/recategorizacion.asp).
- This version allows simulations through January 31, 2027, using the Argentine calendar. This is a local review date. Outside the period, `categories` still shows the historical table with `in_period: false`. Verify current official values before making decisions.

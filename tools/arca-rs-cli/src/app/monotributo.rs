//! Local comparison with one dated ARCA table. Never query a taxpayer,
//! a profile or the voucher journal. Only the caller supplies assumptions.
use super::{Options, Result, Value, home, json};
use arca_rs_invoicing::Amount;
use serde::Deserialize;
use time::{Date, macros::date};

const SOURCE: &str = "https://www.arca.gob.ar/monotributo/categorias.asp";
const FROM: Date = date!(2026 - 08 - 01);
// Local freshness cutoff. Require a reviewed table before February.
const THROUGH: Date = date!(2027 - 01 - 31);
const MAX_INPUT: u64 = 4 * 1024;
const MAX_GOODS_PRICE: u64 = 71_684_077;
const SCALE: u64 = 100;
const USAGE: &str = "Usá arca monotributo categories [A…K], simulate services|goods INGRESOS o simulate - para JSON por stdin.";
const BAD_INPUT: &str = "Revisá el JSON. Indicá activity, income y parámetros opcionales como textos decimales con punto.";
const BAD_NUMBER: &str =
    "Usá números sin signo ni separadores de miles y hasta dos decimales con punto.";
const NOTICE: &str = "Referencia nacional general con SIPA y obra social individual. Verificá los parámetros, excepciones y aportes que correspondan en ARCA.";

// Money is always in centavos. Area in m² and annual energy in kWh.
struct Category {
    id: &'static str,
    income: u64,
    area: u64,
    energy: u64,
    rent: u64,
    services_tax: u64,
    goods_tax: u64,
    sipa: u64,
    health: u64,
}

// Source above, effective August 1, 2026. Recompute both monthly totals
// from their components. Tests compare them with the printed totals.
const CATEGORIES: [Category; 11] = [
    Category {
        id: "A",
        income: 1_200_941_045,
        area: 30,
        energy: 3_330,
        rent: 279_288_615,
        services_tax: 558_577,
        goods_tax: 558_577,
        sipa: 1_824_686,
        health: 2_569_455,
    },
    Category {
        id: "B",
        income: 1_759_518_274,
        area: 45,
        energy: 5_000,
        rent: 279_288_615,
        services_tax: 1_061_298,
        goods_tax: 1_061_298,
        sipa: 2_007_155,
        health: 2_569_455,
    },
    Category {
        id: "C",
        income: 2_467_049_431,
        area: 60,
        energy: 6_700,
        rent: 381_694_441,
        services_tax: 1_824_686,
        goods_tax: 1_675_732,
        sipa: 2_207_871,
        health: 2_569_455,
    },
    Category {
        id: "D",
        income: 3_062_865_143,
        area: 85,
        energy: 10_000,
        rent: 381_694_441,
        services_tax: 2_979_079,
        goods_tax: 2_774_267,
        sipa: 2_428_658,
        health: 3_053_556,
    },
    Category {
        id: "E",
        income: 3_602_823_133,
        area: 110,
        energy: 13_000,
        rent: 484_100_266,
        services_tax: 5_585_773,
        goods_tax: 4_431_379,
        sipa: 2_671_524,
        health: 3_723_848,
    },
    Category {
        id: "F",
        income: 4_515_165_941,
        area: 150,
        energy: 16_500,
        rent: 484_100_266,
        services_tax: 7_857_320,
        goods_tax: 5_771_964,
        sipa: 2_938_676,
        health: 4_282_425,
    },
    Category {
        id: "G",
        income: 5_399_579_887,
        area: 200,
        energy: 20_000,
        rent: 577_196_469,
        services_tax: 14_299_576,
        goods_tax: 7_149_787,
        sipa: 4_114_146,
        health: 4_617_572,
    },
    Category {
        id: "H",
        income: 8_192_466_037,
        area: 200,
        energy: 20_000,
        rent: 837_865_845,
        services_tax: 40_962_331,
        goods_tax: 20_481_164,
        sipa: 5_759_804,
        health: 5_548_533,
    },
    Category {
        id: "I",
        income: 9_169_976_190,
        area: 200,
        energy: 20_000,
        rent: 837_865_845,
        services_tax: 81_459_179,
        goods_tax: 32_583_671,
        sipa: 8_063_726,
        health: 6_851_881,
    },
    Category {
        id: "J",
        income: 10_501_251_920,
        area: 200,
        energy: 20_000,
        rent: 837_865_845,
        services_tax: 97_751_014,
        goods_tax: 39_100_407,
        sipa: 11_289_216,
        health: 7_689_746,
    },
    Category {
        id: "K",
        income: 12_661_083_875,
        area: 200,
        energy: 20_000,
        rent: 837_865_845,
        services_tax: 136_851_420,
        goods_tax: 45_617_140,
        sipa: 15_804_902,
        health: 8_788_282,
    },
];

fn decimal(n: u64) -> String {
    format!("{}.{:02}", n / SCALE, n % SCALE)
}

impl Category {
    fn monthly(&self, goods: bool) -> u64 {
        let tax = if goods {
            self.goods_tax
        } else {
            self.services_tax
        };
        tax + self.sipa + self.health
    }

    fn row(&self) -> Value {
        json!({
            "id": self.id, "max_income": decimal(self.income),
            "services": decimal(self.monthly(false)), "goods": decimal(self.monthly(true)),
        })
    }

    fn detail(&self) -> Value {
        let mut row = self.row();
        row["max_area_m2"] = self.area.into();
        row["max_energy_kwh"] = self.energy.into();
        row["max_rent"] = decimal(self.rent).into();
        row["max_unit_price"] = decimal(MAX_GOODS_PRICE).into();
        row["services_tax"] = decimal(self.services_tax).into();
        row["goods_tax"] = decimal(self.goods_tax).into();
        row["sipa"] = decimal(self.sipa).into();
        row["health"] = decimal(self.health).into();
        row
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input<'a> {
    activity: &'a str,
    income: &'a str,
    rent: Option<&'a str>,
    area: Option<&'a str>,
    energy: Option<&'a str>,
    unit_price: Option<&'a str>,
}

fn number(raw: &str) -> Result<u64> {
    raw.parse::<Amount>()
        .map(Amount::cents)
        .map_err(|_| BAD_NUMBER.into())
}

fn simulate(input: Input<'_>) -> Result<Value> {
    let goods = match input.activity {
        "services" => false,
        "goods" => true,
        _ => return Err(USAGE.into()),
    };
    if !goods && input.unit_price.is_some() {
        return Err("El precio unitario solo corresponde a ventas de bienes (goods).".into());
    }
    let income = number(input.income)?;
    let rent = input.rent.map(number).transpose()?;
    let area = input.area.map(number).transpose()?;
    let energy = input.energy.map(number).transpose()?;
    let unit_price = input.unit_price.map(number).transpose()?;
    if unit_price == Some(0) {
        return Err("Indicá un precio unitario positivo.".into());
    }

    // Never silently treat an omitted parameter as a verified zero.
    let mut missing = Vec::new();
    let mut exceeded = Vec::new();
    let mut candidate = 0;
    let mut compare = |key, value: Option<u64>, limit: fn(&Category) -> u64| {
        let Some(value) = value else {
            missing.push(key);
            return;
        };
        match CATEGORIES.iter().position(|cat| value <= limit(cat)) {
            Some(index) => candidate = candidate.max(index),
            None => exceeded.push(key),
        }
    };
    compare("income", Some(income), |c| c.income);
    compare("rent", rent, |c| c.rent);
    compare("area", area, |c| c.area * SCALE);
    compare("energy", energy, |c| c.energy * SCALE);
    if goods {
        compare("unit_price", unit_price, |_| MAX_GOODS_PRICE);
    }
    let mut result = json!({
        "activity": input.activity,
        "missing_parameters": missing,
        "exceeded": exceeded,
        "partial": !missing.is_empty(),
        "category": null,
        "monthly_reference": null,
    });
    if !exceeded.is_empty() {
        result["title"] = "Monotributo · Parámetros fuera de la tabla".into();
        result["message"] = "Uno o más valores superan los topes publicados. Revisá el caso en ARCA. No se determinó una exclusión.".into();
        return Ok(result);
    }
    let category = &CATEGORIES[candidate];
    result["category"] = category.id.into();
    result["monthly_reference"] = decimal(category.monthly(goods)).into();
    result["income_margin"] = decimal(category.income - income).into();
    let status = if missing.is_empty() {
        "Simulación"
    } else {
        "Simulación parcial"
    };
    result["title"] = format!("Monotributo · {status} · Categoría {}", category.id).into();
    result["message"] = if missing.is_empty() {
        NOTICE.into()
    } else {
        format!("Faltan parámetros. La categoría puede cambiar al completarlos. {NOTICE}").into()
    };
    Ok(result)
}

fn from_json(bytes: &[u8]) -> Result<Value> {
    simulate(serde_json::from_slice(bytes).map_err(|_| BAD_INPUT)?)
}

fn at(day: Date, args: &[&str]) -> Result<Value> {
    let current = (FROM..=THROUGH).contains(&day);
    let mut data = match args {
        [] | ["categories"] => json!({
            "title": "Monotributo · Topes anuales y cuotas mensuales en ARS",
            "rows": CATEGORIES.iter().map(Category::row).collect::<Vec<_>>(),
            "message": NOTICE,
        }),
        ["categories", "--full"] => json!({
            "title":"Monotributo · Todos los parámetros", "rows":CATEGORIES.iter().map(Category::detail).collect::<Vec<_>>(),"message":NOTICE,
        }),
        ["categories", id] => {
            let category = CATEGORIES
                .iter()
                .find(|c| c.id.eq_ignore_ascii_case(id))
                .ok_or(USAGE)?;
            let mut details = category.detail();
            details["next"] = CATEGORIES
                .iter()
                .find(|c| c.income > category.income)
                .map_or(Value::Null, Category::row);
            details["title"] = format!("Monotributo · Categoría {}", category.id).into();
            details["message"] = NOTICE.into();
            details
        }
        ["simulate", ..] if !current => {
            return Err(format!(
                "La tabla local está fuera de período. Actualizá la CLI y verificá los valores en {SOURCE}"
            ));
        }
        ["simulate", "-"] => {
            let bytes =
                crate::bounded(std::io::stdin().lock(), MAX_INPUT).map_err(|_| BAD_INPUT)?;
            from_json(&bytes)?
        }
        ["simulate", activity, income, opts @ ..] => {
            let mut options =
                Options::new(opts, &["--rent", "--area", "--energy", "--unit-price"], &[])?;
            simulate(Input {
                activity,
                income,
                rent: options.take("--rent"),
                area: options.take("--area"),
                energy: options.take("--energy"),
                unit_price: options.take("--unit-price"),
            })?
        }
        _ => return Err(USAGE.into()),
    };
    data["source"] = SOURCE.into();
    data["effective_from"] = FROM.to_string().into();
    data["review_by"] = THROUGH.to_string().into();
    data["in_period"] = current.into();
    data["currency"] = "ARS".into();
    if !current {
        data["title"] = "Monotributo · Tabla fuera de período".into();
        data["message"] = "Solo referencia histórica. Consultá la tabla vigente en ARCA antes de usar estos importes.".into();
    }
    Ok(data)
}

// Never derive a registration from income, presumed activity or a tax ID.
// Only match unambiguous labels returned by the registration service.
fn reported(day: Date, label: Option<&str>, period: Option<i32>) -> Value {
    let upper = label.unwrap_or_default().trim().to_uppercase();
    let name = upper
        .strip_prefix("CATEGORÍA ")
        .or_else(|| upper.strip_prefix("CATEGORIA "))
        .unwrap_or(&upper);
    let letter = name
        .split_once(" - ")
        .map_or(name, |(first, _)| first)
        .trim();
    let found = CATEGORIES.iter().position(|row| row.id == letter);
    let current = (FROM..=THROUGH).contains(&day);
    let Some(index) = found else {
        return json!({"title":"Monotributo · Constancia v2","status":"unconfirmed","source":"Constancia v2",
            "category":null,"period":null,"rows":[],"message":"La constancia no permite confirmar una categoría. Verificá la inscripción del emisor. No se infiere una baja."});
    };
    let rows = if current {
        CATEGORIES[index..]
            .iter()
            .take(2)
            .map(Category::row)
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };
    let period = period.filter(|n| (190001..=999912).contains(n) && (1..=12).contains(&(n % 100)));
    json!({"title":"Monotributo · Categoría informada","status":"reported","category":CATEGORIES[index].id,"period":period,"source":"Constancia v2",
        "rows":rows,"table_source":SOURCE,"effective_from":FROM.to_string(),"review_by":THROUGH.to_string(),"in_period":current,
        "message":if current {"Categoría del padrón. La tabla local muestra su fila y la siguiente, si existe. Revisá el período informado y la vigencia de los importes."}else{"Tabla fuera de período. Solo se muestra el dato del padrón."}})
}

pub(super) fn registration(
    record: &arca_rs_registry::Record<arca_rs::services::ws_sr_constancia_inscripcion::Persona>,
) -> Value {
    use arca_rs_registry::{Inference, Tax};
    let day = home::now().date();
    if let Inference::Inferred(evidence) = record.vat()
        && evidence.tax == Tax::Monotributo
        && let Some(category) = record
            .data()
            .datos_monotributo
            .as_ref()
            .and_then(|section| section.categoria_monotributo.as_ref())
        && category
            .id_impuesto
            .is_none_or(|tax| tax == evidence.tax.code())
    {
        reported(
            day,
            category.descripcion_categoria.as_deref(),
            category.periodo,
        )
    } else {
        reported(day, None, None)
    }
}

pub(super) fn run(args: &[&str]) -> Result<Value> {
    at(home::now().date(), args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_and_local_table_have_separate_evidence() {
        let c = reported(FROM, Some("Categoría C - Servicios"), Some(202608));
        assert_eq!(c["category"], "C");
        assert_eq!(c["rows"][1]["id"], "D");
        let k = reported(FROM, Some("K"), None);
        assert_eq!(k["rows"].as_array().unwrap().len(), 1);
        let stale = reported(THROUGH.next_day().unwrap(), Some("C"), Some(202613));
        assert_eq!(stale["category"], "C");
        assert!(stale["period"].is_null());
        assert_eq!(stale["rows"], json!([]));
        for label in [
            None,
            Some("C o D"),
            Some("CATEGORIA Z"),
            Some("CATEGORIA A/B"),
        ] {
            let r = reported(FROM, label, None);
            assert_eq!(r["status"], "unconfirmed");
            assert!(r["category"].is_null());
        }
        let rows = at(FROM, &["categories", "--full"]).unwrap();
        assert_eq!(rows["rows"].as_array().unwrap().len(), 11);
        assert!(at(FROM, &["categories", "K"]).unwrap()["next"].is_null());
    }

    #[test]
    fn monthly_components_equal_arca_table_and_all_income_boundaries_are_inclusive() {
        let printed = [
            ("A", 4952718, 4952718),
            ("B", 5637908, 5637908),
            ("C", 6602012, 6453058),
            ("D", 8461293, 8256481),
            ("E", 11981145, 10826751),
            ("F", 15078421, 12993065),
            ("G", 23031294, 15881505),
            ("H", 52270668, 31789501),
            ("I", 96374786, 47499278),
            ("J", 116729976, 58079369),
            ("K", 161444604, 70210324),
        ];
        for (i, (id, services, goods)) in printed.into_iter().enumerate() {
            let category = &CATEGORIES[i];
            assert_eq!(category.id, id);
            assert_eq!(category.monthly(false), services);
            assert_eq!(category.monthly(true), goods);
            let row = at(FROM, &["categories", id]).unwrap();
            assert_eq!(row["max_unit_price"], "716840.77");
            let exact = at(FROM, &["simulate", "services", &decimal(category.income)]).unwrap();
            assert_eq!(exact["category"], id);
            assert_eq!(exact["income_margin"], "0.00");
            assert_eq!(exact["monthly_reference"], decimal(services));
            let over = at(
                THROUGH,
                &["simulate", "goods", &decimal(category.income + 1)],
            )
            .unwrap();
            assert_eq!(over["category"], json!(CATEGORIES.get(i + 1).map(|c| c.id)));
        }
    }

    #[test]
    fn estimates_the_highest_applicable_bracket_and_marks_missing_inputs() {
        let input = [
            "simulate",
            "goods",
            "1",
            "--area",
            "30.01",
            "--energy",
            "5000.01",
            "--rent",
            "3816944.42",
            "--unit-price",
            "716840.77",
        ];
        let row = at(FROM, &input).unwrap();
        assert_eq!(row["category"], "E");
        assert_eq!(row["monthly_reference"], "108267.51");
        assert_eq!(row["partial"], false);
        let partial = at(FROM, &["simulate", "goods", "1"]).unwrap();
        assert_eq!(partial["partial"], true);
        assert_eq!(
            partial["missing_parameters"],
            json!(["rent", "area", "energy", "unit_price"])
        );
        let stdin = from_json(br#"{"activity":"goods","income":"1","area":"30.01","energy":"5000.01","rent":"3816944.42","unit_price":"716840.77"}"#).unwrap();
        assert_eq!(stdin["category"], row["category"]);
        assert_eq!(stdin["monthly_reference"], row["monthly_reference"]);
    }

    #[test]
    fn reports_every_parameter_outside_the_table_without_a_fabricated_fee() {
        let row = at(
            FROM,
            &[
                "simulate",
                "goods",
                "126610838.76",
                "--area",
                "200.01",
                "--energy",
                "20000.01",
                "--rent",
                "8378658.46",
                "--unit-price",
                "716840.78",
            ],
        )
        .unwrap();
        assert!(row["category"].is_null());
        assert!(row["monthly_reference"].is_null());
        assert_eq!(
            row["exceeded"],
            json!(["income", "rent", "area", "energy", "unit_price"])
        );
    }

    #[test]
    fn stale_or_future_tables_cannot_simulate_or_consume_stdin() {
        for day in [date!(2026 - 07 - 31), date!(2027 - 02 - 01)] {
            assert!(at(day, &["simulate", "services", "1"]).is_err());
            assert!(at(day, &["simulate", "-"]).is_err());
            let data = at(day, &[]).unwrap();
            assert_eq!(data["in_period"], false);
            assert_eq!(data["rows"].as_array().unwrap().len(), 11);
        }
    }

    #[test]
    fn rejects_incompatible_parameters_ambiguous_amounts_and_unknown_input_without_echoing() {
        assert!(at(FROM, &["categories", "L"]).is_err());
        assert!(at(FROM, &["simulate", "services", "100", "--unit-price", "10"]).is_err());
        assert!(
            at(
                FROM,
                &["simulate", "goods", "100", "--area", "1", "--area", "2"]
            )
            .is_err()
        );
        assert!(at(FROM, &["simulate", "goods", "100", "--unit-price", "0"]).is_err());
        for bad in ["+8", "-0.01", "0.001", "1.234,56", "1e10", "", "sensitive"] {
            assert_eq!(
                at(FROM, &["simulate", "goods", bad]).unwrap_err(),
                BAD_NUMBER
            );
        }
        assert_eq!(
            from_json(br#"{"activity":"goods","income":"10","extra":"sensitive"}"#).unwrap_err(),
            BAD_INPUT
        );
        assert_eq!(
            from_json(br#"{"activity":"goods","income":10}"#).unwrap_err(),
            BAD_INPUT
        );
    }
}

#[cfg(test)]
mod registration_tests {
    use super::*;
    use arca_rs::{Cuit, Nillable, services::ws_sr_constancia_inscripcion as ci};
    use arca_rs_registry::{Lookup, Tax};

    #[test]
    fn active_registry_evidence_is_required_and_private_fields_stay_out() {
        let id = "30000000007".parse::<Cuit>().unwrap();
        let tax = Tax::Monotributo.code();
        for (status, category_tax, expected) in [
            ("ACTIVO", tax, "reported"),
            ("INACTIVO", tax, "unconfirmed"),
            ("ACTIVO", Tax::Vat.code(), "unconfirmed"),
        ] {
            let reply = ci::GetPersonaV2Response {
                persona_return: Some(ci::PersonaReturn {
                    datos_generales: Some(ci::DatosGenerales {
                        apellido: None,
                        caracterizacion: vec![],
                        dependencia: None,
                        domicilio_fiscal: None,
                        es_sucesion: None,
                        estado_clave: Some(status.into()),
                        fecha_contrato_social: None,
                        fecha_fallecimiento: None,
                        id_persona: Some(id.as_str().parse().unwrap()),
                        mes_cierre: None,
                        nombre: Some("Persona sintética".into()),
                        razon_social: None,
                        tipo_clave: None,
                        tipo_persona: None,
                    }),
                    datos_monotributo: Some(ci::DatosMonotributo {
                        actividad: vec![],
                        actividad_jurisdiccional: vec![],
                        actividad_monotributista: None,
                        categoria_monotributo: Some(ci::Categoria {
                            descripcion_categoria: Some("CATEGORIA B".into()),
                            id_categoria: None,
                            id_impuesto: Some(category_tax),
                            periodo: Some(202608),
                        }),
                        componente_de_sociedad: vec![],
                        jurisdiccion: vec![],
                        impuesto: vec![Nillable::Value(ci::Impuesto {
                            descripcion_impuesto: None,
                            estado_impuesto: Some("AC".into()),
                            id_impuesto: Some(tax),
                            motivo: None,
                            periodo: Some(202608),
                        })],
                    }),
                    datos_regimen_general: None,
                    error_constancia: None,
                    error_monotributo: None,
                    error_regimen_general: None,
                    metadata: Some(ci::Metadata {
                        fecha_hora: Some("2026-08-01T12:00:00-03:00".into()),
                        servidor: None,
                    }),
                }),
            };
            let record = Lookup::new(&id).unwrap().match_registration(reply).unwrap();
            let value = registration(&record);
            assert_eq!(value["status"], expected);
            assert!(!value.to_string().contains("Persona sintética"));
            assert!(!value.to_string().contains(id.as_str()));
        }
    }
}

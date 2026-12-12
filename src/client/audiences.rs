//! Additional names from the WSASS service directory, checked 2026-12-12.
//! These are public service identifiers, never per-account authorizations.
use super::Service;
use crate::{Environment, Error};

fn sandbox_name(id: &'static str) -> Option<&'static str> {
    Some(match id {
        "jaza" => "wsjaza",
        "wgestabref" => "wGesTabRef",
        "wutidestinaciones" => "wutiDestinaciones",
        "wdepmovimientos" => "wdepMovimientos",
        "wssv" => "wssv3",
        "wscec"
        | "wslum"
        | "wsrgiva"
        | "wsicdb"
        | "wgestiendaslibres"
        | "wutigopdeclaraciones"
        | "wconsdeclaracion"
        | "wconsrecaudacion"
        | "wconscuit"
        | "wconsdepositariofiel"
        | "wgescomunicacionembarque"
        | "wconscomunicacionembarque"
        | "wgescouparticulares"
        | "wgesinformacionanticipada"
        | "wgesinv"
        | "wconsdepfiel" => id,
        // WSASS has two case variants of WDiaUtiDes. WSDDJJ uses a
        // profile-specific name. Both require a confirmed association.
        _ => return None,
    })
}

impl Service {
    pub(super) fn audience(
        self,
        environment: Environment,
        configured: Option<&'static str>,
    ) -> Result<&'static str, Error> {
        // Retain an existing application-specific association for bindings
        // that previously lacked a default, in either environment.
        if self.ticket.is_empty()
            && let Some(name) = configured
        {
            return Ok(name);
        }
        if environment == Environment::Homologation
            && let Some(name) = sandbox_name(self.id)
        {
            return Ok(name);
        }
        if self.ticket.is_empty() {
            Err(Error::Configuration("set ticket_service for this binding"))
        } else {
            Ok(self.ticket)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(id: &'static str, ticket: &'static str) -> Service {
        Service {
            id,
            ticket,
            namespace: "",
            sandbox: "",
            production: "",
            extra_namespaces: "",
            soap12: false,
        }
    }

    #[test]
    fn directory_names_are_scoped_to_homologation() {
        let service = sample("wssv", "wssv");
        assert_eq!(
            service.audience(Environment::Homologation, None).unwrap(),
            "wssv3"
        );
        assert_eq!(
            service.audience(Environment::Production, None).unwrap(),
            "wssv"
        );
        let service = sample("jaza", "");
        assert_eq!(
            service.audience(Environment::Homologation, None).unwrap(),
            "wsjaza"
        );
        assert!(service.audience(Environment::Production, None).is_err());
        assert_eq!(
            service
                .audience(Environment::Homologation, Some("my-profile"))
                .unwrap(),
            "my-profile"
        );
    }

    #[test]
    fn preserve_case_and_reject_ambiguous_associations() {
        assert_eq!(
            sample("wgestabref", "")
                .audience(Environment::Homologation, None)
                .unwrap(),
            "wGesTabRef"
        );
        for name in ["wdiautides", "wsddjj"] {
            for env in [Environment::Homologation, Environment::Production] {
                let service = sample(name, "");
                assert!(matches!(
                    service.audience(env, None),
                    Err(Error::Configuration(_))
                ));
                assert_eq!(
                    service.audience(env, Some("local-profile")).unwrap(),
                    "local-profile"
                );
            }
        }
    }
}

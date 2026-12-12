//! Macros for the checked-in document/literal bindings. The inputs contain only
//! contract constants. Authentication parameters never appear in public models.

macro_rules! record {
    ($name:ident $label:literal [$($before:literal => $src:literal),*] {
        $($field:ident: $ty:ty => $tag:literal $(+ $middle:literal)?),* $(,)?
    } [$($after:literal => $end:literal),*]) => {
        #[doc = concat!("Contract record for `", $label, "`. Credentials are supplied by the client.")]
        #[derive(Clone, PartialEq, Eq)]
        pub struct $name {
            $(
                #[doc = concat!("Contract field `", $tag, "` in schema order.")]
                pub $field: $ty,
            )*
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(concat!(stringify!($name), "([redacted])"))
            }
        }

        impl crate::wire::Wire for $name {
            fn read(n: roxmltree::Node<'_, '_>, ns: &str) -> Result<Self, crate::Error> {
                #[allow(unused_mut)]
                let mut fields = crate::wire::Fields::new(n,ns)?;
                $(fields.skip_credential($before,$src)?;)*
                let result = Self {
                    $($field: {
                        let value = <$ty as crate::wire::Wire>::field(&mut fields,$tag)?;
                        $(fields.require($middle)?;)?
                        value
                    },)*
                };
                $(fields.skip_credential($after,$end)?;)*
                fields.finish()?;
                Ok(result)
            }

            fn write(&self, _w: &mut crate::wire::Writer<'_>) -> Result<(), crate::Error> {
                $(_w.inject($before,$src)?;)*
                $(crate::wire::Wire::emit(&self.$field,_w,$tag)?; $(_w.inject($middle,"cuit")?;)?)*
                $(_w.inject($after,$end)?;)*
                Ok(())
            }
        }
    };
}

macro_rules! operation {
    ($ty:ident => $response:ident, $name:literal, $req:literal, $res:literal, $action:literal, $auth:literal, $write:literal) => {
        impl crate::client::Sealed for $ty {
            const ROUTE: crate::client::Route = crate::client::Route {
                service: SERVICE,
                input: $req,
                output: $res,
                action: $action,
                authenticated: $auth,
                write: $write,
            };
        }
        impl crate::Operation for $ty {
            type Response = $response;
            const NAME: &'static str = $name;
        }
    };
}

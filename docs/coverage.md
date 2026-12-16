# Operation coverage

Snapshot on 2026-12-13. [Service results](services.md) · [Source register](sources.md) · [Verification](verification.md) · [Usage](../README.md)

**Operation effects in 0.2.0.** WSRGIVA's `consultarConstanciaPorLote_v2` can notify the taxpayer digitally, as described on [page 8 of ARCA's manual](https://www.arca.gob.ar/ws/documentacion/manuales/manualdesarrolladorWSRGIVA.pdf#page=8). Ten detail methods in `wutidestinaciones` can remove items from the pending list for a taxpayer or location. See [section b and the examples on pages 11–12](https://www.arca.gob.ar/genericos/documentos/ManualDesarrollo_WutiDestinaciones.pdf#page=11). WSFECREDSCA’s `consultarFacturasAceptadas` can move available invoices into pending receipt. See [the SCA manual, page 22](https://servicioscf.afip.gob.ar/facturadecreditoelectronica/documentos/Manual_Desarrollador_WSFECREDSCA-1.3.0.pdf#page=22). Treat all twelve as potential writes. The 0.1.0 snapshot classified them as reads. This correction changes the split to 570 reads, 234 possible writes and one login. The recorded live results are unchanged.

Each named operation appears once per service. Public sources disagree in places and additional interfaces may require private agreements. Services with no reliable operation list appear only in the source register. An SDK binding may be available even if the account cannot use it.

- **Typed** means the request can be sent using the linked module. For SOAP the last column gives the Rust request type. For SETI it gives the client method. An empty routing entry in the source register requires explicit configuration.
- **XSD** includes the original synthetic pair and further valid XML variants for each operation. The [transport tests](../src/contracts.rs) check real local HTTP, SOAP action, success, a fault and a reply for another operation. See the source notes for normalized and secondary schemas. These tests do not establish fiscal validity.
- **Manual** uses SUD examples with the same HTTP tests. **CMS** covers WSAA signing, login and renewal. **HTTP** means an exchange with a local test server. **Write** signals a possible side effect. A lost reply requires reconciliation. **Read** is the SDK’s query classification. `Client::execute` sends once. The opt-in [read policy](workspace.md#time-bounded-reads) allows automatic retries for 18 reviewed WSFEv1 reads only.
- **Live** records the outcome in homologación. A pass requires a successful check. An unavailable or incomplete list is inconclusive. A WSAA denial before dispatch leaves the operation marked No. The [authenticated test](../tests/homologation.rs) covers WSAA login and WSFE reference queries. It checks both a normal quote and a business error for the same operation, counted once. The [single catalog test](../tests/reference.rs) and [grouped catalog test](../tests/expanded.rs) check authenticated reference data with fixed queries. Repeated diagnostics count once per operation. For additional issuer setup, **Private check** records only that the method was tested. No per-method outcome or issuer data is published. The [registry checks](verification.md#registry-checks) cover a public parameter collection and an ARCA test record, both using WSAA. Other passes are public status or version checks. A response cannot establish broader permissions or downstream availability.
- **Synthetic check** records a [lookup with test inputs](verification.md#synthetic-lookups) sent in homologación. Some inputs deliberately test rejection. Only the invocation is recorded, and it contributes neither a pass nor a failure. A listed selector alone never counts as a call.
- **Docs** links to Rust contract definitions or implementation notes. Account permissions and service eligibility remain external requirements.

**811** named operations · **805** typed · **233** passed in homologación (63 public and 170 authenticated). ¹ MTXCA supplemental schema. ² WSCTA manual schema. ³ WSCEC name normalization.

| Service | Operation | Implemented | Offline | Live in homologación | Docs | Evidence or blocker |
|---|---|---|---|---|---|---|
| wsaa | loginCms | Typed | CMS · HTTP · login | Pass | Rustdoc | [Automatic ticket](../src/auth.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FECAEAConsultar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [FeCaeaConsultar](../src/services/wsfev1.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfev1 | FECAEARegInformativo | Typed | XSD · HTTP · write | No | Rustdoc | [FeCaeaRegInformativo](../src/services/wsfev1.rs) |
| wsfev1 | FECAEASinMovimientoConsultar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [FeCaeaSinMovimientoConsultar](../src/services/wsfev1.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfev1 | FECAEASinMovimientoInformar | Typed | XSD · HTTP · write | No | Rustdoc | [FeCaeaSinMovimientoInformar](../src/services/wsfev1.rs) |
| wsfev1 | FECAEASolicitar | Typed | XSD · HTTP · write | No | Rustdoc | [FeCaeaSolicitar](../src/services/wsfev1.rs) |
| wsfev1 | FECAESolicitar | Typed | XSD · HTTP · write | No | Rustdoc | [FeCaeSolicitar](../src/services/wsfev1.rs) |
| wsfev1 | FECompConsultar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [FeCompConsultar](../src/services/wsfev1.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfev1 | FECompTotXRequest | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeCompTotXRequest](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FECompUltimoAutorizado | Typed | XSD · HTTP · read | Private check | Rustdoc | [FeCompUltimoAutorizado](../src/services/wsfev1.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsfev1 | FEDummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeDummy](../src/services/wsfev1.rs) |
| wsfev1 | FEParamGetActividades | Typed | XSD · HTTP · read | No usable list | Rustdoc | [FeParamGetActividades](../src/services/wsfev1.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsfev1 | FEParamGetCondicionIvaReceptor | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetCondicionIvaReceptor](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FEParamGetCotizacion | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetCotizacion](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FEParamGetPtosVenta | Typed | XSD · HTTP · read | No usable list | Rustdoc | [FeParamGetPtosVenta](../src/services/wsfev1.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsfev1 | FEParamGetTiposCbte | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetTiposCbte](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FEParamGetTiposConcepto | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetTiposConcepto](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FEParamGetTiposDoc | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetTiposDoc](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FEParamGetTiposIva | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetTiposIva](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FEParamGetTiposMonedas | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetTiposMonedas](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FEParamGetTiposOpcional | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetTiposOpcional](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FEParamGetTiposPaises | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetTiposPaises](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsfev1 | FEParamGetTiposTributos | Typed | XSD · HTTP · read | Pass | Rustdoc | [FeParamGetTiposTributos](../src/services/wsfev1.rs) · [Authenticated](verification.md#authenticated-homologación) |
| wsseg | SEGAuthorize | Typed | XSD · HTTP · write | No | Rustdoc | [SegAuthorize](../src/services/wsseg.rs) |
| wsseg | SEGDummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [SegDummy](../src/services/wsseg.rs) |
| wsseg | SEGGetCMP | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [SegGetCmp](../src/services/wsseg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsseg | SEGGetCondicionIvaReceptor | Typed | XSD · HTTP · read | Pass | Rustdoc | [SegGetCondicionIvaReceptor](../src/services/wsseg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsseg | SEGGetLast_CMP | Typed | XSD · HTTP · read | Private check | Rustdoc | [SegGetLastCmp](../src/services/wsseg.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsseg | SEGGetLast_ID | Typed | XSD · HTTP · read | Private check | Rustdoc | [SegGetLastId](../src/services/wsseg.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsseg | SEGGetPARAM_Ctz | Typed | XSD · HTTP · read | Pass | Rustdoc | [SegGetParamCtz](../src/services/wsseg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsseg | SEGGetPARAM_MON | Typed | XSD · HTTP · read | Pass | Rustdoc | [SegGetParamMon](../src/services/wsseg.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsseg | SEGGetPARAM_Tipo_Cbte | Typed | XSD · HTTP · read | Pass | Rustdoc | [SegGetParamTipoCbte](../src/services/wsseg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsseg | SEGGetPARAM_Tipo_IVA | Typed | XSD · HTTP · read | Pass | Rustdoc | [SegGetParamTipoIva](../src/services/wsseg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsseg | SEGGetPARAM_Tipo_doc | Typed | XSD · HTTP · read | Pass | Rustdoc | [SegGetParamTipoDoc](../src/services/wsseg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXAuthorize | Typed | XSD · HTTP · write | No | Rustdoc | [FexAuthorize](../src/services/wsfexv1.rs) |
| wsfexv1 | FEXCheck_Permiso | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [FexCheckPermiso](../src/services/wsfexv1.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfexv1 | FEXDummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexDummy](../src/services/wsfexv1.rs) |
| wsfexv1 | FEXGetCMP | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [FexGetCmp](../src/services/wsfexv1.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfexv1 | FEXGetLast_CMP | Typed | XSD · HTTP · read | Private check | Rustdoc | [FexGetLastCmp](../src/services/wsfexv1.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsfexv1 | FEXGetLast_ID | Typed | XSD · HTTP · read | Private check | Rustdoc | [FexGetLastId](../src/services/wsfexv1.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsfexv1 | FEXGetPARAM_Actividades | Typed | XSD · HTTP · read | Private check | Rustdoc | [FexGetParamActividades](../src/services/wsfexv1.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsfexv1 | FEXGetPARAM_Cbte_Tipo | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamCbteTipo](../src/services/wsfexv1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXGetPARAM_Ctz | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamCtz](../src/services/wsfexv1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXGetPARAM_DST_CUIT | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamDstCuit](../src/services/wsfexv1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXGetPARAM_DST_pais | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamDstPais](../src/services/wsfexv1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXGetPARAM_Idiomas | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamIdiomas](../src/services/wsfexv1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXGetPARAM_Incoterms | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamIncoterms](../src/services/wsfexv1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXGetPARAM_MON | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamMon](../src/services/wsfexv1.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsfexv1 | FEXGetPARAM_MON_CON_COTIZACION | Typed | XSD · HTTP · read | No usable data | Rustdoc | [FexGetParamMonConCotizacion](../src/services/wsfexv1.rs) · [Catalog check](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXGetPARAM_Opcionales | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamOpcionales](../src/services/wsfexv1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXGetPARAM_PtoVenta | Typed | XSD · HTTP · read | Private check | Rustdoc | [FexGetParamPtoVenta](../src/services/wsfexv1.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsfexv1 | FEXGetPARAM_Tipo_Expo | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamTipoExpo](../src/services/wsfexv1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfexv1 | FEXGetPARAM_UMed | Typed | XSD · HTTP · read | Pass | Rustdoc | [FexGetParamUMed](../src/services/wsfexv1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | autorizarComprobante | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarComprobante](../src/services/wsct.rs) |
| wsct | consultarCUITsPaises | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCuiTsPaises](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarCodigosItemTurismo | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCodigosItemTurismo](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarComprobanteTipoPVentaNro | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarComprobanteTipoPVentaNro](../src/services/wsct.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsct | consultarCondicionesIVA | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCondicionesIva](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarCotizacion | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCotizacion](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarFormasPago | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarFormasPago](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarMonedas | Typed | XSD · HTTP · read | Catalog not validated | Rustdoc | [ConsultarMonedas](../src/services/wsct.rs) · [Catalog check](verification.md#additional-read-only-checks) |
| wsct | consultarNovedades | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarNovedades](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarPaises | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarPaises](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarPuntosVenta | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarPuntosVenta](../src/services/wsct.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsct | consultarRelacionEmisorReceptor | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarRelacionEmisorReceptor](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarTiposComprobantes | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposComprobantes](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarTiposCuenta | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposCuenta](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarTiposDatosAdicionales | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposDatosAdicionales](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarTiposDocumento | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposDocumento](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarTiposIVA | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposIva](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarTiposItem | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposItem](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarTiposTarjeta | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposTarjeta](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarTiposTributo | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposTributo](../src/services/wsct.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsct | consultarUltimoComprobanteAutorizado | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarUltimoComprobanteAutorizado](../src/services/wsct.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsct | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsct.rs) |
| wsmtxca | autorizarAjusteIVA | Typed | XSD¹ · HTTP · write | No | Rustdoc | [AutorizarAjusteIva](../src/services/wsmtxca.rs) |
| wsmtxca | autorizarComprobante | Typed | XSD¹ · HTTP · write | No | Rustdoc | [AutorizarComprobante](../src/services/wsmtxca.rs) |
| wsmtxca | consultarActividadesVigentes | Typed | XSD¹ · HTTP · read | Private check | Rustdoc | [ConsultarActividadesVigentes](../src/services/wsmtxca.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsmtxca | consultarAlicuotasIVA | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarAlicuotasIva](../src/services/wsmtxca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsmtxca | consultarCAEA | Typed | XSD¹ · HTTP · read | Synthetic check | Rustdoc | [ConsultarCaea](../src/services/wsmtxca.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsmtxca | consultarCAEAEntreFechas | Typed | XSD¹ · HTTP · read | Synthetic check | Rustdoc | [ConsultarCaeaEntreFechas](../src/services/wsmtxca.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsmtxca | consultarComprobante | Typed | XSD¹ · HTTP · read | Synthetic check | Rustdoc | [ConsultarComprobante](../src/services/wsmtxca.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsmtxca | consultarCondicionesIVA | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarCondicionesIva](../src/services/wsmtxca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsmtxca | consultarCondicionesIVAReceptor | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarCondicionesIvaReceptor](../src/services/wsmtxca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsmtxca | consultarCotizacionMoneda | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarCotizacionMoneda](../src/services/wsmtxca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsmtxca | consultarMonedas | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarMonedas](../src/services/wsmtxca.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsmtxca | consultarPtosVtaCAEANoInformados | Typed | XSD¹ · HTTP · read | Synthetic check | Rustdoc | [ConsultarPtosVtaCaeaNoInformados](../src/services/wsmtxca.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsmtxca | consultarPuntosVenta | Typed | XSD¹ · HTTP · read | Private check | Rustdoc | [ConsultarPuntosVenta](../src/services/wsmtxca.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsmtxca | consultarPuntosVentaCAE | Typed | XSD¹ · HTTP · read | Private check | Rustdoc | [ConsultarPuntosVentaCae](../src/services/wsmtxca.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsmtxca | consultarPuntosVentaCAEA | Typed | XSD¹ · HTTP · read | Private check | Rustdoc | [ConsultarPuntosVentaCaea](../src/services/wsmtxca.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsmtxca | consultarTiposComprobante | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarTiposComprobante](../src/services/wsmtxca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsmtxca | consultarTiposDatosAdicionales | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarTiposDatosAdicionales](../src/services/wsmtxca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsmtxca | consultarTiposDocumento | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarTiposDocumento](../src/services/wsmtxca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsmtxca | consultarTiposTributo | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarTiposTributo](../src/services/wsmtxca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsmtxca | consultarUltimoComprobanteAutorizado | Typed | XSD¹ · HTTP · read | Private check | Rustdoc | [ConsultarUltimoComprobanteAutorizado](../src/services/wsmtxca.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsmtxca | consultarUnidadesMedida | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [ConsultarUnidadesMedida](../src/services/wsmtxca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsmtxca | dummy | Typed | XSD¹ · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsmtxca.rs) |
| wsmtxca | informarAjusteIVACAEA | Typed | XSD¹ · HTTP · write | No | Rustdoc | [InformarAjusteIvacaea](../src/services/wsmtxca.rs) |
| wsmtxca | informarCAEANoUtilizado | Typed | XSD¹ · HTTP · write | No | Rustdoc | [InformarCaeaNoUtilizado](../src/services/wsmtxca.rs) |
| wsmtxca | informarCAEANoUtilizadoPtoVta | Typed | XSD¹ · HTTP · write | No | Rustdoc | [InformarCaeaNoUtilizadoPtoVta](../src/services/wsmtxca.rs) |
| wsmtxca | informarComprobanteCAEA | Typed | XSD¹ · HTTP · write | No | Rustdoc | [InformarComprobanteCaea](../src/services/wsmtxca.rs) |
| wsmtxca | solicitarCAEA | Typed | XSD¹ · HTTP · write | No | Rustdoc | [SolicitarCaea](../src/services/wsmtxca.rs) |
| wsbfev1 | BFEAuthorize | Typed | XSD · HTTP · write | No | Rustdoc | [BfeAuthorize](../src/services/wsbfev1.rs) |
| wsbfev1 | BFEDummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeDummy](../src/services/wsbfev1.rs) |
| wsbfev1 | BFEGetCMP | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [BfeGetCmp](../src/services/wsbfev1.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsbfev1 | BFEGetCotizacion | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetCotizacion](../src/services/wsbfev1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfev1 | BFEGetLast_CMP | Typed | XSD · HTTP · read | Private check | Rustdoc | [BfeGetLastCmp](../src/services/wsbfev1.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsbfev1 | BFEGetLast_ID | Typed | XSD · HTTP · read | Private check | Rustdoc | [BfeGetLastId](../src/services/wsbfev1.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsbfev1 | BFEGetPARAM_CondicionIvaReceptor | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamCondicionIvaReceptor](../src/services/wsbfev1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfev1 | BFEGetPARAM_MON | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamMon](../src/services/wsbfev1.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsbfev1 | BFEGetPARAM_NCM | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamNcm](../src/services/wsbfev1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfev1 | BFEGetPARAM_Tipo_Cbte | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamTipoCbte](../src/services/wsbfev1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfev1 | BFEGetPARAM_Tipo_IVA | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamTipoIva](../src/services/wsbfev1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfev1 | BFEGetPARAM_Tipo_Opc | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamTipoOpc](../src/services/wsbfev1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfev1 | BFEGetPARAM_Tipo_doc | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamTipoDoc](../src/services/wsbfev1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfev1 | BFEGetPARAM_UMed | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamUMed](../src/services/wsbfev1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfev1 | BFEGetPARAM_Zonas | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamZonas](../src/services/wsbfev1.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsagr | Consulta | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [Consulta](../src/services/wsagr.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsagr | ConsultaCantCuit | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultaCantCuit](../src/services/wsagr.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsagr | ConsultaCodResp | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultaCodResp](../src/services/wsagr.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsagr | ConsultaCondRet | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultaCondRet](../src/services/wsagr.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsagr | ConsultaHistorica | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultaHistorica](../src/services/wsagr.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsagr | ConsultaObs | Typed | XSD · HTTP · read | Service errors | Rustdoc | [ConsultaObs](../src/services/wsagr.rs) · [Catalog check](verification.md#expanded-catalog-results) |
| wsagr | ConsultaRectificada | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultaRectificada](../src/services/wsagr.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsagr | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsagr.rs) |
| wsbfe | BFEAuthorize | Typed | XSD · HTTP · write | No | Rustdoc | [BfeAuthorize](../src/services/wsbfe.rs) |
| wsbfe | BFEDummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeDummy](../src/services/wsbfe.rs) |
| wsbfe | BFEGetCMP | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [BfeGetCmp](../src/services/wsbfe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsbfe | BFEGetCotizacion | Typed | XSD · HTTP · read | Service errors | Rustdoc | [BfeGetCotizacion](../src/services/wsbfe.rs) · [Catalog check](verification.md#expanded-catalog-results) |
| wsbfe | BFEGetLast_CMP | Typed | XSD · HTTP · read | Private check | Rustdoc | [BfeGetLastCmp](../src/services/wsbfe.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsbfe | BFEGetLast_ID | Typed | XSD · HTTP · read | Private check | Rustdoc | [BfeGetLastId](../src/services/wsbfe.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsbfe | BFEGetPARAM_CondicionIvaReceptor | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamCondicionIvaReceptor](../src/services/wsbfe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfe | BFEGetPARAM_MON | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamMon](../src/services/wsbfe.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsbfe | BFEGetPARAM_NCM | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamNcm](../src/services/wsbfe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfe | BFEGetPARAM_Tipo_Cbte | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamTipoCbte](../src/services/wsbfe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfe | BFEGetPARAM_Tipo_IVA | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamTipoIva](../src/services/wsbfe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfe | BFEGetPARAM_Tipo_doc | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamTipoDoc](../src/services/wsbfe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfe | BFEGetPARAM_UMed | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamUMed](../src/services/wsbfe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsbfe | BFEGetPARAM_Zonas | Typed | XSD · HTTP · read | Pass | Rustdoc | [BfeGetParamZonas](../src/services/wsbfe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscpe | aceptarEmisionDG | Typed | XSD · HTTP · write | No | Rustdoc | [AceptarEmisionDg](../src/services/wscpe.rs) |
| wscpe | aceptarEmisionDestinoDG | Typed | XSD · HTTP · write | No | Rustdoc | [AceptarEmisionDestinoDg](../src/services/wscpe.rs) |
| wscpe | anularCPE | Typed | XSD · HTTP · write | No | Rustdoc | [AnularCpe](../src/services/wscpe.rs) |
| wscpe | anularCPEEmisionDestinoDG | Typed | XSD · HTTP · write | No | Rustdoc | [AnularCpeEmisionDestinoDg](../src/services/wscpe.rs) |
| wscpe | autorizarCPEAutomotor | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarCpeAutomotor](../src/services/wscpe.rs) |
| wscpe | autorizarCPEAutomotorDG | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarCpeAutomotorDg](../src/services/wscpe.rs) |
| wscpe | autorizarCPEDuctosDG | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarCpeDuctosDg](../src/services/wscpe.rs) |
| wscpe | autorizarCPEEmisionDestinoDG | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarCpeEmisionDestinoDg](../src/services/wscpe.rs) |
| wscpe | autorizarCPEFerroviaria | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarCpeFerroviaria](../src/services/wscpe.rs) |
| wscpe | autorizarCPEFerroviariaDG | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarCpeFerroviariaDg](../src/services/wscpe.rs) |
| wscpe | cerrarContingenciaCPE | Typed | XSD · HTTP · write | No | Rustdoc | [CerrarContingenciaCpe](../src/services/wscpe.rs) |
| wscpe | cerrarContingenciaCPEEmisionDestinoDG | Typed | XSD · HTTP · write | No | Rustdoc | [CerrarContingenciaCpeEmisionDestinoDg](../src/services/wscpe.rs) |
| wscpe | confirmacionDefinitivaCPEAutomotor | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmacionDefinitivaCpeAutomotor](../src/services/wscpe.rs) |
| wscpe | confirmacionDefinitivaCPEAutomotorDG | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmacionDefinitivaCpeAutomotorDg](../src/services/wscpe.rs) |
| wscpe | confirmacionDefinitivaCPEDuctosDG | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmacionDefinitivaCpeDuctosDg](../src/services/wscpe.rs) |
| wscpe | confirmacionDefinitivaCPEFerroviaria | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmacionDefinitivaCpeFerroviaria](../src/services/wscpe.rs) |
| wscpe | confirmacionDefinitivaCPEFerroviariaDG | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmacionDefinitivaCpeFerroviariaDg](../src/services/wscpe.rs) |
| wscpe | confirmarArriboCPE | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmarArriboCpe](../src/services/wscpe.rs) |
| wscpe | consultaCPEFerroviariaPorNroOperativo | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultaCpeFerroviariaPorNroOperativo](../src/services/wscpe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscpe | consultarCPEAutomotor | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCpeAutomotor](../src/services/wscpe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscpe | consultarCPEAutomotorDG | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCpeAutomotorDg](../src/services/wscpe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscpe | consultarCPEDGPendienteActivacion | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarCpedgPendienteActivacion](../src/services/wscpe.rs) |
| wscpe | consultarCPEDuctos | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCpeDuctos](../src/services/wscpe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscpe | consultarCPEEmisionDestinoDG | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCpeEmisionDestinoDg](../src/services/wscpe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscpe | consultarCPEEmitidasDestinoDGPendientesActivacion | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarCpeEmitidasDestinoDgPendientesActivacion](../src/services/wscpe.rs) |
| wscpe | consultarCPEFerroviaria | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCpeFerroviaria](../src/services/wscpe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscpe | consultarCPEFerroviariaDG | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCpeFerroviariaDg](../src/services/wscpe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscpe | consultarCPEPPendientesDeResolucion | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarCpepPendientesDeResolucion](../src/services/wscpe.rs) |
| wscpe | consultarCPEPorDestino | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCpePorDestino](../src/services/wscpe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscpe | consultarCategoriasSemillas | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCategoriasSemillas](../src/services/wscpe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscpe | consultarDerivadosGranarios | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarDerivadosGranarios](../src/services/wscpe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscpe | consultarDomiciliosPorCUIT | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDomiciliosPorCuit](../src/services/wscpe.rs) |
| wscpe | consultarLocalidadesPorProvincia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarLocalidadesPorProvincia](../src/services/wscpe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscpe | consultarLocalidadesProductor | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarLocalidadesProductor](../src/services/wscpe.rs) |
| wscpe | consultarPlantas | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarPlantas](../src/services/wscpe.rs) |
| wscpe | consultarPlantasDG | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarPlantasDg](../src/services/wscpe.rs) |
| wscpe | consultarProvincias | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarProvincias](../src/services/wscpe.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wscpe | consultarRenspa | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRenspa](../src/services/wscpe.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscpe | consultarTiposEmbalaje | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposEmbalaje](../src/services/wscpe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscpe | consultarTiposGrano | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposGrano](../src/services/wscpe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscpe | consultarUltNroOrden | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarUltNroOrden](../src/services/wscpe.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wscpe | consultarUnidadesMedida | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarUnidadesMedida](../src/services/wscpe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscpe | consultarVariedadesSemillas | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarVariedadesSemillas](../src/services/wscpe.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscpe | descargadoDestinoCPE | Typed | XSD · HTTP · write | No | Rustdoc | [DescargadoDestinoCpe](../src/services/wscpe.rs) |
| wscpe | descargadoDestinoCPEEmisionDestinoDG | Typed | XSD · HTTP · write | No | Rustdoc | [DescargadoDestinoCpeEmisionDestinoDg](../src/services/wscpe.rs) |
| wscpe | desvioCPEAutomotor | Typed | XSD · HTTP · write | No | Rustdoc | [DesvioCpeAutomotor](../src/services/wscpe.rs) |
| wscpe | desvioCPEAutomotorDG | Typed | XSD · HTTP · write | No | Rustdoc | [DesvioCpeAutomotorDg](../src/services/wscpe.rs) |
| wscpe | desvioCPEFerroviaria | Typed | XSD · HTTP · write | No | Rustdoc | [DesvioCpeFerroviaria](../src/services/wscpe.rs) |
| wscpe | desvioCPEFerroviariaDG | Typed | XSD · HTTP · write | No | Rustdoc | [DesvioCpeFerroviariaDg](../src/services/wscpe.rs) |
| wscpe | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wscpe.rs) |
| wscpe | editarCPEAutomotor | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpeAutomotor](../src/services/wscpe.rs) |
| wscpe | editarCPEConfirmadaAutomotor | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpeConfirmadaAutomotor](../src/services/wscpe.rs) |
| wscpe | editarCPEConfirmadaDuctos | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpeConfirmadaDuctos](../src/services/wscpe.rs) |
| wscpe | editarCPEConfirmadaFerroviaria | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpeConfirmadaFerroviaria](../src/services/wscpe.rs) |
| wscpe | editarCPEDGAutomotor | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpedgAutomotor](../src/services/wscpe.rs) |
| wscpe | editarCPEDGConfirmadaAutomotor | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpedgConfirmadaAutomotor](../src/services/wscpe.rs) |
| wscpe | editarCPEDGConfirmadaFerroviaria | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpedgConfirmadaFerroviaria](../src/services/wscpe.rs) |
| wscpe | editarCPEDGDuctos | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpedgDuctos](../src/services/wscpe.rs) |
| wscpe | editarCPEDGFerroviaria | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpedgFerroviaria](../src/services/wscpe.rs) |
| wscpe | editarCPEFerroviaria | Typed | XSD · HTTP · write | No | Rustdoc | [EditarCpeFerroviaria](../src/services/wscpe.rs) |
| wscpe | informarContingencia | Typed | XSD · HTTP · write | No | Rustdoc | [InformarContingencia](../src/services/wscpe.rs) |
| wscpe | informarContingenciaEmisionDestinoDG | Typed | XSD · HTTP · write | No | Rustdoc | [InformarContingenciaEmisionDestinoDg](../src/services/wscpe.rs) |
| wscpe | nuevoDestinoDestinatarioCPEAutomotor | Typed | XSD · HTTP · write | No | Rustdoc | [NuevoDestinoDestinatarioCpeAutomotor](../src/services/wscpe.rs) |
| wscpe | nuevoDestinoDestinatarioCPEAutomotorDG | Typed | XSD · HTTP · write | No | Rustdoc | [NuevoDestinoDestinatarioCpeAutomotorDg](../src/services/wscpe.rs) |
| wscpe | nuevoDestinoDestinatarioCPEEmisionDestinoDG | Typed | XSD · HTTP · write | No | Rustdoc | [NuevoDestinoDestinatarioCpeEmisionDestinoDg](../src/services/wscpe.rs) |
| wscpe | nuevoDestinoDestinatarioCPEFerroviaria | Typed | XSD · HTTP · write | No | Rustdoc | [NuevoDestinoDestinatarioCpeFerroviaria](../src/services/wscpe.rs) |
| wscpe | nuevoDestinoDestinatarioCPEFerroviariaDG | Typed | XSD · HTTP · write | No | Rustdoc | [NuevoDestinoDestinatarioCpeFerroviariaDg](../src/services/wscpe.rs) |
| wscpe | rechazarEmisionDG | Typed | XSD · HTTP · write | No | Rustdoc | [RechazarEmisionDg](../src/services/wscpe.rs) |
| wscpe | rechazarEmisionDestinoDG | Typed | XSD · HTTP · write | No | Rustdoc | [RechazarEmisionDestinoDg](../src/services/wscpe.rs) |
| wscpe | rechazoCPE | Typed | XSD · HTTP · write | No | Rustdoc | [RechazoCpe](../src/services/wscpe.rs) |
| wscpe | regresoOrigenCPEAutomotor | Typed | XSD · HTTP · write | No | Rustdoc | [RegresoOrigenCpeAutomotor](../src/services/wscpe.rs) |
| wscpe | regresoOrigenCPEAutomotorDG | Typed | XSD · HTTP · write | No | Rustdoc | [RegresoOrigenCpeAutomotorDg](../src/services/wscpe.rs) |
| wscpe | regresoOrigenCPEEmisionDestinoDG | Typed | XSD · HTTP · write | No | Rustdoc | [RegresoOrigenCpeEmisionDestinoDg](../src/services/wscpe.rs) |
| wscpe | regresoOrigenCPEFerroviaria | Typed | XSD · HTTP · write | No | Rustdoc | [RegresoOrigenCpeFerroviaria](../src/services/wscpe.rs) |
| wscpe | regresoOrigenCPEFerroviariaDG | Typed | XSD · HTTP · write | No | Rustdoc | [RegresoOrigenCpeFerroviariaDg](../src/services/wscpe.rs) |
| wscta | dummy | Typed | XSD² · HTTP · read | HTTP 404 | Rustdoc | [Dummy](../src/services/wscta.rs) |
| wscta | getCertificadoPDF | Typed | XSD² · HTTP · read | No | Rustdoc | [GetCertificadoPdf](../src/services/wscta.rs) |
| wscta | rechazarCertificado | Typed | XSD² · HTTP · write | No | Rustdoc | [RechazarCertificado](../src/services/wscta.rs) |
| wscta | aprobarCertificado | Typed | XSD² · HTTP · write | No | Rustdoc | [AprobarCertificado](../src/services/wscta.rs) |
| wscdc | ComprobanteConstatar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ComprobanteConstatar](../src/services/wscdc.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wscdc | ComprobanteDummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [ComprobanteDummy](../src/services/wscdc.rs) |
| wscdc | ComprobantesModalidadConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [ComprobantesModalidadConsultar](../src/services/wscdc.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscdc | ComprobantesTipoConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [ComprobantesTipoConsultar](../src/services/wscdc.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wscdc | DocumentosTipoConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [DocumentosTipoConsultar](../src/services/wscdc.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wscdc | OpcionalesTipoConsultar | Typed | XSD · HTTP · read | Service errors | Rustdoc | [OpcionalesTipoConsultar](../src/services/wscdc.rs) · [Catalog check](verification.md#expanded-catalog-results) |
| ws_sr_constancia_inscripcion | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/ws_sr_constancia_inscripcion.rs) |
| ws_sr_constancia_inscripcion | getPersona | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPersona](../src/services/ws_sr_constancia_inscripcion.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_constancia_inscripcion | getPersonaList | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPersonaList](../src/services/ws_sr_constancia_inscripcion.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_constancia_inscripcion | getPersonaList_v2 | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPersonaListV2](../src/services/ws_sr_constancia_inscripcion.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_constancia_inscripcion | getPersonaList_v3 | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPersonaListV3](../src/services/ws_sr_constancia_inscripcion.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_constancia_inscripcion | getPersona_v2 | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPersonaV2](../src/services/ws_sr_constancia_inscripcion.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_constancia_inscripcion | getPersona_v3 | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPersonaV3](../src/services/ws_sr_constancia_inscripcion.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_padron_a4 | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/ws_sr_padron_a4.rs) |
| ws_sr_padron_a4 | getPersona | Typed | XSD · HTTP · read | Pass | Rustdoc | [GetPersona](../src/services/ws_sr_padron_a4.rs) · [Authenticated](verification.md#registry-checks) |
| ws_sr_padron_a10 | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/ws_sr_padron_a10.rs) |
| ws_sr_padron_a10 | getPersona | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPersona](../src/services/ws_sr_padron_a10.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_padron_a13 | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/ws_sr_padron_a13.rs) |
| ws_sr_padron_a13 | getIdPersonaListByDocumento | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetIdPersonaListByDocumento](../src/services/ws_sr_padron_a13.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_padron_a13 | getPersona | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPersona](../src/services/ws_sr_padron_a13.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_padron_a13 | getPersonaV2 | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPersonaV2](../src/services/ws_sr_padron_a13.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| ws_sr_padron_a100 | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/ws_sr_padron_a100.rs) |
| ws_sr_padron_a100 | getParameterCollectionByName | Typed | XSD · HTTP · read | Pass | Rustdoc | [GetParameterCollectionByName](../src/services/ws_sr_padron_a100.rs) · [Authenticated](verification.md#registry-checks) |
| wscec | consultarComprobantesExpoCodigoConsulta | Typed | XSD³ · HTTP · read | No | Rustdoc | [ConsultarComprobantesExpoCodigoConsulta](../src/services/wscec.rs) |
| wscec | consultarComprobantesExpoInscripcion | Typed | XSD · HTTP · write | No | Rustdoc | [ConsultarComprobantesExpoInscripcion](../src/services/wscec.rs) |
| wscec | consultarComprobantesExpoPeriodo | Typed | XSD · HTTP · write | No | Rustdoc | [ConsultarComprobantesExpoPeriodo](../src/services/wscec.rs) |
| wscec | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wscec.rs) |
| wscec | obtenerConsultas | Typed | XSD · HTTP · read | No | Rustdoc | [ObtenerConsultas](../src/services/wscec.rs) |
| wsapoc | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsapoc.rs) |
| wsapoc | GetAll | Typed | XSD · HTTP · read | No | Rustdoc | [GetAll](../src/services/wsapoc.rs) |
| wsapoc | GetAllByPublicacion | Typed | XSD · HTTP · read | No | Rustdoc | [GetAllByPublicacion](../src/services/wsapoc.rs) |
| wsapoc | GetPublicacionAPOC | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [GetPublicacionApoc](../src/services/wsapoc.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| sud_restricciones | dummy | Typed | Manual · HTTP · read | Connect failed | Rustdoc | [Dummy](../src/services/sud_restricciones.rs) |
| sud_restricciones | tieneDeuda | Typed | Manual · HTTP · read | No | Rustdoc | [TieneDeuda](../src/services/sud_restricciones.rs) |
| sud_restricciones | tieneDeudaV2 | Typed | Manual · HTTP · read | No | Rustdoc | [TieneDeudaV2](../src/services/sud_restricciones.rs) |
| wsccomu | consultarComunicaciones | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarComunicaciones](../src/services/wsccomu.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsccomu | consultarEstados | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarEstados](../src/services/wsccomu.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsccomu | consultarSistemasPublicadores | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarSistemasPublicadores](../src/services/wsccomu.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsccomu | consumirComunicacion | Typed | XSD · HTTP · write | No | Rustdoc | [ConsumirComunicacion](../src/services/wsccomu.rs) |
| wsccomu | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsccomu.rs) |
| wscreatevep | createVEP | No | No | No | Gap | Retired by ARCA. See SETI. |
| wscreatevep | dummy | No | No | No | Gap | Retired by ARCA. See SETI. |
| wscreatevep | findMyVEPByNroVEP | No | No | No | Gap | Retired by ARCA. See SETI. |
| wscreatevep | findMyVEPByTransactionId | No | No | No | Gap | Retired by ARCA. See SETI. |
| setiws-pago-api | GET /dummy | Typed | HTTP · read | Pass | Rustdoc | [status](../src/seti.rs) |
| setiws-pago-api | GET /api/v1/veps | Typed | HTTP · read | No | Rustdoc | [lookup](../src/seti.rs) |
| setiws-pago-api | POST /api/v1/veps | Typed | HTTP · write | No | Rustdoc | [create](../src/seti.rs) |
| setiws-pago-api | GET /api/v2/veps | Typed | HTTP · read | No | Rustdoc | [lookup_batch](../src/seti.rs) |
| setiws-pago-api | POST /api/v2/veps | Typed | HTTP · write | No | Rustdoc | [create_batch](../src/seti.rs) |
| setiws-pago-api | GET /api/v1/preveps/{cuit} | Typed | HTTP · read | No | Rustdoc | [pre_veps](../src/seti.rs) |
| setiws-pago-api | GET /.well-known/jwks.json | Typed | HTTP · read | No | Rustdoc | [jwks](../src/seti.rs) |
| jaza | consultarIdsMEInformadas | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarIdsMeInformadas](../src/services/jaza.rs) |
| jaza | consultarIdsMEPendientes | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarIdsMePendientes](../src/services/jaza.rs) |
| jaza | consultarLoteME | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarLoteMe](../src/services/jaza.rs) |
| jaza | consultarMEInformada | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarMeInformada](../src/services/jaza.rs) |
| jaza | consultarResumenDiaOtros | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarResumenDiaOtros](../src/services/jaza.rs) |
| jaza | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/jaza.rs) |
| jaza | informarLoteME | Typed | XSD · HTTP · write | No | Rustdoc | [InformarLoteMe](../src/services/jaza.rs) |
| jaza | informarResumenDiaME | Typed | XSD · HTTP · write | No | Rustdoc | [InformarResumenDiaMe](../src/services/jaza.rs) |
| jaza | informarResumenDiaOtros | Typed | XSD · HTTP · write | No | Rustdoc | [InformarResumenDiaOtros](../src/services/jaza.rs) |
| jaza | removerResumenDiaME | Typed | XSD · HTTP · write | No | Rustdoc | [RemoverResumenDiaMe](../src/services/jaza.rs) |
| jaza | responderSolicitudME | Typed | XSD · HTTP · write | No | Rustdoc | [ResponderSolicitudMe](../src/services/jaza.rs) |
| wslum | consultarBonificacionesPenalizaciones | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarBonificacionesPenalizaciones](../src/services/wslum.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslum | consultarLiquidacionPorCae | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarLiquidacionPorCae](../src/services/wslum.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslum | consultarLiquidacionPorNroComprobante | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarLiquidacionPorNroComprobante](../src/services/wslum.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslum | consultarLocalidadesPorProvincia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarLocalidadesPorProvincia](../src/services/wslum.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslum | consultarOtrosImpuestos | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarOtrosImpuestos](../src/services/wslum.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslum | consultarProvincias | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarProvincias](../src/services/wslum.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wslum | consultarPuntosVenta | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarPuntosVenta](../src/services/wslum.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslum | consultarUltimoNroComprobantePorPtoVta | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarUltimoNroComprobantePorPtoVta](../src/services/wslum.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslum | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wslum.rs) |
| wslum | generarLiquidacion | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarLiquidacion](../src/services/wslum.rs) |
| wslca | consultarCondicionesVenta | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCondicionesVenta](../src/services/wslca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslca | consultarLiquidacionPorNroComprobante | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarLiquidacionPorNroComprobante](../src/services/wslca.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslca | consultarLocalidadesPorProvincia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarLocalidadesPorProvincia](../src/services/wslca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslca | consultarMediosPago | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarMediosPago](../src/services/wslca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslca | consultarOtrosConceptos | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarOtrosConceptos](../src/services/wslca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslca | consultarProvincias | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarProvincias](../src/services/wslca.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wslca | consultarPuntosVenta | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarPuntosVenta](../src/services/wslca.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslca | consultarTiposComprobante | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposComprobante](../src/services/wslca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslca | consultarTributos | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTributos](../src/services/wslca.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslca | consultarUltimoNroComprobantePorPtoVta | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarUltimoNroComprobantePorPtoVta](../src/services/wslca.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslca | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wslca.rs) |
| wslca | generarAjusteFisico | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarAjusteFisico](../src/services/wslca.rs) |
| wslca | generarAjustePrecio | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarAjustePrecio](../src/services/wslca.rs) |
| wslca | generarLiquidacion | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarLiquidacion](../src/services/wslca.rs) |
| wsltv | ajustarLiquidacion | Typed | XSD · HTTP · write | No | Rustdoc | [AjustarLiquidacion](../src/services/wsltv.rs) |
| wsltv | consultarCondicionesVenta | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCondicionesVenta](../src/services/wsltv.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsltv | consultarDepositosAcopio | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDepositosAcopio](../src/services/wsltv.rs) |
| wsltv | consultarLiquidacionXCAE | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarLiquidacionXcae](../src/services/wsltv.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsltv | consultarLiquidacionXNroComprobante | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarLiquidacionXNroComprobante](../src/services/wsltv.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsltv | consultarProvincias | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarProvincias](../src/services/wsltv.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsltv | consultarPuntosVentas | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarPuntosVentas](../src/services/wsltv.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsltv | consultarRetencionesTabacaleras | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarRetencionesTabacaleras](../src/services/wsltv.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsltv | consultarTotalesDeClasesPorComprobantesParaAjustar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarTotalesDeClasesPorComprobantesParaAjustar](../src/services/wsltv.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsltv | consultarTributos | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTributos](../src/services/wsltv.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsltv | consultarUltimoComprobanteXPuntoVenta | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarUltimoComprobanteXPuntoVenta](../src/services/wsltv.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsltv | consultarVariedadesClasesTabaco | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarVariedadesClasesTabaco](../src/services/wsltv.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsltv | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsltv.rs) |
| wsltv | generarAjusteFisico | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarAjusteFisico](../src/services/wsltv.rs) |
| wsltv | generarLiquidacion | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarLiquidacion](../src/services/wsltv.rs) |
| wslpg | ajustePorContratoConsultar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [AjustePorContratoConsultar](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | ajusteXCoeConsultar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [AjusteXCoeConsultar](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | ajusteXNroOrdenConsultar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [AjusteXNroOrdenConsultar](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | asociarLiquidacionAContrato | Typed | XSD · HTTP · write | No | Rustdoc | [AsociarLiquidacionAContrato](../src/services/wslpg.rs) |
| wslpg | campaniasConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [CampaniasConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | cgAutorizar | Typed | XSD · HTTP · write | No | Rustdoc | [CgAutorizar](../src/services/wslpg.rs) |
| wslpg | cgBuscarCertConSaldoDisponible | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [CgBuscarCertConSaldoDisponible](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | cgBuscarCtg | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [CgBuscarCtg](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | cgConfirmarAnulacion | Typed | XSD · HTTP · write | No | Rustdoc | [CgConfirmarAnulacion](../src/services/wslpg.rs) |
| wslpg | cgConsultarUltimoNroOrden | Typed | XSD · HTTP · read | Private check | Rustdoc | [CgConsultarUltimoNroOrden](../src/services/wslpg.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslpg | cgConsultarXCoe | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [CgConsultarXCoe](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | cgConsultarXNroOrden | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [CgConsultarXNroOrden](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | cgInformarCalidad | Typed | XSD · HTTP · write | No | Rustdoc | [CgInformarCalidad](../src/services/wslpg.rs) |
| wslpg | cgSolicitarAnulacion | Typed | XSD · HTTP · write | No | Rustdoc | [CgSolicitarAnulacion](../src/services/wslpg.rs) |
| wslpg | codigoGradoEntregadoXTipoGranoConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [CodigoGradoEntregadoXTipoGranoConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | codigoGradoReferenciaConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [CodigoGradoReferenciaConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wslpg.rs) |
| wslpg | liquidacionAjustarContrato | Typed | XSD · HTTP · write | No | Rustdoc | [LiquidacionAjustarContrato](../src/services/wslpg.rs) |
| wslpg | liquidacionAjustarUnificado | Typed | XSD · HTTP · write | No | Rustdoc | [LiquidacionAjustarUnificado](../src/services/wslpg.rs) |
| wslpg | liquidacionAnular | Typed | XSD · HTTP · write | No | Rustdoc | [LiquidacionAnular](../src/services/wslpg.rs) |
| wslpg | liquidacionAutorizar | Typed | XSD · HTTP · write | No | Rustdoc | [LiquidacionAutorizar](../src/services/wslpg.rs) |
| wslpg | liquidacionPorContratoConsultar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [LiquidacionPorContratoConsultar](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | liquidacionUltimoNroOrdenConsultar | Typed | XSD · HTTP · read | Private check | Rustdoc | [LiquidacionUltimoNroOrdenConsultar](../src/services/wslpg.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslpg | liquidacionXCoeConsultar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [LiquidacionXCoeConsultar](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | liquidacionXNroOrdenConsultar | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [LiquidacionXNroOrdenConsultar](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | localidadXProvinciaConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [LocalidadXProvinciaConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | lpgAnularContraDocumento | Typed | XSD · HTTP · write | No | Rustdoc | [LpgAnularContraDocumento](../src/services/wslpg.rs) |
| wslpg | lpgAutorizarAnticipo | Typed | XSD · HTTP · write | No | Rustdoc | [LpgAutorizarAnticipo](../src/services/wslpg.rs) |
| wslpg | lpgCancelarAnticipo | Typed | XSD · HTTP · write | No | Rustdoc | [LpgCancelarAnticipo](../src/services/wslpg.rs) |
| wslpg | lsgAjustarXCoe | Typed | XSD · HTTP · write | No | Rustdoc | [LsgAjustarXCoe](../src/services/wslpg.rs) |
| wslpg | lsgAjustarXContrato | Typed | XSD · HTTP · write | No | Rustdoc | [LsgAjustarXContrato](../src/services/wslpg.rs) |
| wslpg | lsgAnular | Typed | XSD · HTTP · write | No | Rustdoc | [LsgAnular](../src/services/wslpg.rs) |
| wslpg | lsgAnularContraDocumento | Typed | XSD · HTTP · write | No | Rustdoc | [LsgAnularContraDocumento](../src/services/wslpg.rs) |
| wslpg | lsgAsociarAContrato | Typed | XSD · HTTP · write | No | Rustdoc | [LsgAsociarAContrato](../src/services/wslpg.rs) |
| wslpg | lsgAutorizar | Typed | XSD · HTTP · write | No | Rustdoc | [LsgAutorizar](../src/services/wslpg.rs) |
| wslpg | lsgConsultarUltimoNroOrden | Typed | XSD · HTTP · read | Private check | Rustdoc | [LsgConsultarUltimoNroOrden](../src/services/wslpg.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslpg | lsgConsultarXCoe | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [LsgConsultarXCoe](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | lsgConsultarXContrato | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [LsgConsultarXContrato](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | lsgConsultarXNroOrden | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [LsgConsultarXNroOrden](../src/services/wslpg.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslpg | provinciasConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [ProvinciasConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wslpg | puertoConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [PuertoConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | tipoActividadConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [TipoActividadConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | tipoActividadRepresentadoConsultar | Typed | XSD · HTTP · read | Private check | Rustdoc | [TipoActividadRepresentadoConsultar](../src/services/wslpg.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslpg | tipoCertificadoDepositoConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [TipoCertificadoDepositoConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | tipoDeduccionConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [TipoDeduccionConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | tipoGranoConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [TipoGranoConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | tipoOperacionXActividadConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [TipoOperacionXActividadConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslpg | tipoRetencionConsultar | Typed | XSD · HTTP · read | Pass | Rustdoc | [TipoRetencionConsultar](../src/services/wslpg.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarCaracteresParticipante | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCaracteresParticipante](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarCategorias | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCategorias](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarCategoriasPorMotivo | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCategoriasPorMotivo](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarConceptosAvicola | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarConceptosAvicola](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarCortes | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarCortes](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarGastos | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarGastos](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarLiquidacionAvicolaPorNroComp | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarLiquidacionAvicolaPorNroComp](../src/services/wslsp.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslsp | consultarLiquidacionPorNroComprobante | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarLiquidacionPorNroComprobante](../src/services/wslsp.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wslsp | consultarLocalidadesPorProvincia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarLocalidadesPorProvincia](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarMotivos | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarMotivos](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarOperaciones | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarOperaciones](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarProvincias | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarProvincias](../src/services/wslsp.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wslsp | consultarPuntosVenta | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarPuntosVenta](../src/services/wslsp.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslsp | consultarRazas | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarRazas](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarTiposComprobante | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposComprobante](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarTiposLiquidacion | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposLiquidacion](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarTributos | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTributos](../src/services/wslsp.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wslsp | consultarUltimoNroComprobantePorPtoVta | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarUltimoNroComprobantePorPtoVta](../src/services/wslsp.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wslsp | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wslsp.rs) |
| wslsp | generarAjuste | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarAjuste](../src/services/wslsp.rs) |
| wslsp | generarAjusteAvicola | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarAjusteAvicola](../src/services/wslsp.rs) |
| wslsp | generarLiquidacion | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarLiquidacion](../src/services/wslsp.rs) |
| wslsp | generarLiquidacionAvicola | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarLiquidacionAvicola](../src/services/wslsp.rs) |
| miargentina | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/miargentina.rs) |
| miargentina | ObtenerInformacionLaboral | Typed | XSD · HTTP · read | No | Rustdoc | [ObtenerInformacionLaboral](../src/services/miargentina.rs) |
| miargentina | ObtenerResumenLiquidacion | No | No | No | Gap | Manual 2.2 only. [Sandbox reports method missing](https://webserviceshomoext.afip.gob.ar/miargentina-ws/servicios.asmx?op=ObtenerResumenLiquidacion). |
| wsddjj | consulta | Typed | XSD · HTTP · read | No | Rustdoc | [Consulta](../src/services/wsddjj.rs) |
| wsddjj | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsddjj.rs) |
| wsddjj | upload | Typed | XSD · HTTP · write | No | Rustdoc | [Upload](../src/services/wsddjj.rs) |
| wsrgiva | consultarConstanciaPorLote_v2 | Typed | XSD · HTTP · write | No | Rustdoc | [ConsultarConstanciaPorLoteV2](../src/services/wsrgiva.rs) |
| wsrgiva | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsrgiva.rs) |
| wstabaco | confirmarCambioTitularSinMovFisico | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmarCambioTitularSinMovFisico](../src/services/wstabaco.rs) |
| wstabaco | consultarCathesSolicitados | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCathesSolicitados](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarCathesVinculados | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCathesVinculados](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarElaboracionProductos | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarElaboracionProductos](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarExistenciaInicialCata | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarExistenciaInicialCata](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarParametrosProductivos | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarParametrosProductivos](../src/services/wstabaco.rs) |
| wstabaco | consultarSolicCambioTitularAprobadas | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarSolicCambioTitularAprobadas](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarSolicCambioTitularPendientes | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarSolicCambioTitularPendientes](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarSolicCambioTitularRechazadas | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarSolicCambioTitularRechazadas](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarSolicDesnatPendientes | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarSolicDesnatPendientes](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarSolicDesnatProcesadas | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarSolicDesnatProcesadas](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarSolicitudCambioTitular | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarSolicitudCambioTitular](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarSolicitudDesnaturalizacion | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarSolicitudDesnaturalizacion](../src/services/wstabaco.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wstabaco | consultarTiposComprobante | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposComprobante](../src/services/wstabaco.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wstabaco | consultarTiposEstadoCathe | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposEstadoCathe](../src/services/wstabaco.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wstabaco | consultarTiposEstadoSolicitudCambioTitular | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposEstadoSolicitudCambioTitular](../src/services/wstabaco.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wstabaco | consultarTiposMercaderia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposMercaderia](../src/services/wstabaco.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wstabaco | consultarTiposProductoElaborado | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposProductoElaborado](../src/services/wstabaco.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wstabaco | consultarTiposResultadoDesnaturalizacion | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposResultadoDesnaturalizacion](../src/services/wstabaco.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wstabaco | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wstabaco.rs) |
| wstabaco | informarElaboracionProductos | Typed | XSD · HTTP · write | No | Rustdoc | [InformarElaboracionProductos](../src/services/wstabaco.rs) |
| wstabaco | informarExistenciaInicialCata | Typed | XSD · HTTP · write | No | Rustdoc | [InformarExistenciaInicialCata](../src/services/wstabaco.rs) |
| wstabaco | informarParametrosProductivos | Typed | XSD · HTTP · write | No | Rustdoc | [InformarParametrosProductivos](../src/services/wstabaco.rs) |
| wstabaco | solicitarCambioTitularSinMovFisico | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarCambioTitularSinMovFisico](../src/services/wstabaco.rs) |
| wstabaco | solicitarCathesTabacoElaborado | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarCathesTabacoElaborado](../src/services/wstabaco.rs) |
| wstabaco | solicitarCathesTabacoImportado | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarCathesTabacoImportado](../src/services/wstabaco.rs) |
| wstabaco | solicitarDesnaturalizacion | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarDesnaturalizacion](../src/services/wstabaco.rs) |
| wstabaco | vincularCathesTabacoElaborado | Typed | XSD · HTTP · write | No | Rustdoc | [VincularCathesTabacoElaborado](../src/services/wstabaco.rs) |
| wstabaco | vincularCathesTabacoImportado | Typed | XSD · HTTP · write | No | Rustdoc | [VincularCathesTabacoImportado](../src/services/wstabaco.rs) |
| wsicdb | consultarBeneficios | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarBeneficios](../src/services/wsicdb.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsicdb | consultarEnteExentoLey25413 | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarEnteExentoLey25413](../src/services/wsicdb.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsicdb | consultarEntesExentosLey25413 | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarEntesExentosLey25413](../src/services/wsicdb.rs) |
| wsicdb | consultarEstadoCuentaPorFecha | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarEstadoCuentaPorFecha](../src/services/wsicdb.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsicdb | consultarEstados | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarEstados](../src/services/wsicdb.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsicdb | consultarInscriptosRegistro | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarInscriptosRegistro](../src/services/wsicdb.rs) |
| wsicdb | consultarNovedadesPorFecha | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarNovedadesPorFecha](../src/services/wsicdb.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsicdb | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsicdb.rs) |
| wsremharina | anularRemito | Typed | XSD · HTTP · write | No | Rustdoc | [AnularRemito](../src/services/wsremharina.rs) |
| wsremharina | autorizarRemito | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarRemito](../src/services/wsremharina.rs) |
| wsremharina | consultarAduanas | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarAduanas](../src/services/wsremharina.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremharina | consultarCodigosDomicilio | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCodigosDomicilio](../src/services/wsremharina.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremharina | consultarEstadosRemito | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarEstadosRemito](../src/services/wsremharina.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremharina | consultarPaises | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarPaises](../src/services/wsremharina.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremharina | consultarProvincias | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarProvincias](../src/services/wsremharina.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsremharina | consultarPuntosEmision | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarPuntosEmision](../src/services/wsremharina.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsremharina | consultarReceptoresValidos | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarReceptoresValidos](../src/services/wsremharina.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremharina | consultarRemito | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemito](../src/services/wsremharina.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremharina | consultarRemitosAutorizador | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitosAutorizador](../src/services/wsremharina.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremharina | consultarRemitosEmisor | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitosEmisor](../src/services/wsremharina.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremharina | consultarRemitosReceptor | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitosReceptor](../src/services/wsremharina.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremharina | consultarTiposComprobante | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposComprobante](../src/services/wsremharina.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremharina | consultarTiposContingencia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposContingencia](../src/services/wsremharina.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremharina | consultarTiposEmbalaje | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposEmbalaje](../src/services/wsremharina.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremharina | consultarTiposEstado | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposEstado](../src/services/wsremharina.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremharina | consultarTiposMercaderia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposMercaderia](../src/services/wsremharina.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremharina | consultarUltimoRemitoEmitido | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarUltimoRemitoEmitido](../src/services/wsremharina.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremharina | consultarUnidadesVenta | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarUnidadesVenta](../src/services/wsremharina.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremharina | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsremharina.rs) |
| wsremharina | emitirRemito | Typed | XSD · HTTP · write | No | Rustdoc | [EmitirRemito](../src/services/wsremharina.rs) |
| wsremharina | generarRemito | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarRemito](../src/services/wsremharina.rs) |
| wsremharina | informarContingencia | Typed | XSD · HTTP · write | No | Rustdoc | [InformarContingencia](../src/services/wsremharina.rs) |
| wsremharina | modificarViaje | Typed | XSD · HTTP · write | No | Rustdoc | [ModificarViaje](../src/services/wsremharina.rs) |
| wsremharina | registrarExportacion | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarExportacion](../src/services/wsremharina.rs) |
| wsremharina | registrarRecepcion | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarRecepcion](../src/services/wsremharina.rs) |
| wsremharina | registrarRedestino | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarRedestino](../src/services/wsremharina.rs) |
| wsremharina | registrarReingreso | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarReingreso](../src/services/wsremharina.rs) |
| wsremazucar | autorizarRemitoTitular | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarRemitoTitular](../src/services/wsremazucar.rs) |
| wsremazucar | confirmarExportacionMercaderia | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmarExportacionMercaderia](../src/services/wsremazucar.rs) |
| wsremazucar | confirmarRecepcionMercaderia | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmarRecepcionMercaderia](../src/services/wsremazucar.rs) |
| wsremazucar | consultarAduanas | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarAduanas](../src/services/wsremazucar.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremazucar | consultarCodigosDomicilio | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCodigosDomicilio](../src/services/wsremazucar.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremazucar | consultarEstadosRemito | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarEstadosRemito](../src/services/wsremazucar.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremazucar | consultarPaises | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarPaises](../src/services/wsremazucar.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremazucar | consultarPuntosEmision | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarPuntosEmision](../src/services/wsremazucar.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsremazucar | consultarRedesOperativasTrenes | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarRedesOperativasTrenes](../src/services/wsremazucar.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremazucar | consultarRemito | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemito](../src/services/wsremazucar.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremazucar | consultarRemitosEmisor | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitosEmisor](../src/services/wsremazucar.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremazucar | consultarRemitosReceptor | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitosReceptor](../src/services/wsremazucar.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremazucar | consultarRemitosTitular | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitosTitular](../src/services/wsremazucar.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremazucar | consultarTiposComprobante | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposComprobante](../src/services/wsremazucar.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremazucar | consultarTiposContingencia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposContingencia](../src/services/wsremazucar.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremazucar | consultarTiposEmbalaje | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposEmbalaje](../src/services/wsremazucar.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsremazucar | consultarTiposEstado | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposEstado](../src/services/wsremazucar.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremazucar | consultarTiposMercaderia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposMercaderia](../src/services/wsremazucar.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremazucar | consultarTiposTitular | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposTitular](../src/services/wsremazucar.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremazucar | consultarUnidadesMedida | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarUnidadesMedida](../src/services/wsremazucar.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremazucar | convalidarEmisor | Typed | XSD · HTTP · write | No | Rustdoc | [ConvalidarEmisor](../src/services/wsremazucar.rs) |
| wsremazucar | corregirConvalidacionEmisor | Typed | XSD · HTTP · write | No | Rustdoc | [CorregirConvalidacionEmisor](../src/services/wsremazucar.rs) |
| wsremazucar | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsremazucar.rs) |
| wsremazucar | emitirRemito | Typed | XSD · HTTP · write | No | Rustdoc | [EmitirRemito](../src/services/wsremazucar.rs) |
| wsremazucar | generarRemito | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarRemito](../src/services/wsremazucar.rs) |
| wsremazucar | informarContingencia | Typed | XSD · HTTP · write | No | Rustdoc | [InformarContingencia](../src/services/wsremazucar.rs) |
| wsremazucar | modificarConductor | Typed | XSD · HTTP · write | No | Rustdoc | [ModificarConductor](../src/services/wsremazucar.rs) |
| wsremcarne | anularRemito | Typed | XSD · HTTP · write | No | Rustdoc | [AnularRemito](../src/services/wsremcarne.rs) |
| wsremcarne | autorizarRemito | Typed | XSD · HTTP · write | No | Rustdoc | [AutorizarRemito](../src/services/wsremcarne.rs) |
| wsremcarne | consultarCodigosDomicilio | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCodigosDomicilio](../src/services/wsremcarne.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremcarne | consultarEstadosRemito | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarEstadosRemito](../src/services/wsremcarne.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremcarne | consultarGruposCarne | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarGruposCarne](../src/services/wsremcarne.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremcarne | consultarProvincias | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarProvincias](../src/services/wsremcarne.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsremcarne | consultarPuntosEmision | Typed | XSD · HTTP · read | Private check | Rustdoc | [ConsultarPuntosEmision](../src/services/wsremcarne.rs) · [Issuer setup](verification.md#issuer-configuration) |
| wsremcarne | consultarReceptoresValidos | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarReceptoresValidos](../src/services/wsremcarne.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremcarne | consultarRemito | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemito](../src/services/wsremcarne.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremcarne | consultarRemitoImporte | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitoImporte](../src/services/wsremcarne.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremcarne | consultarRemitosAutorizador | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitosAutorizador](../src/services/wsremcarne.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremcarne | consultarRemitosEmisor | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitosEmisor](../src/services/wsremcarne.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremcarne | consultarRemitosReceptor | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarRemitosReceptor](../src/services/wsremcarne.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremcarne | consultarTiposCarne | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposCarne](../src/services/wsremcarne.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremcarne | consultarTiposCategoriaEmisor | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposCategoriaEmisor](../src/services/wsremcarne.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremcarne | consultarTiposCategoriaReceptor | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposCategoriaReceptor](../src/services/wsremcarne.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremcarne | consultarTiposComprobante | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposComprobante](../src/services/wsremcarne.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremcarne | consultarTiposContingencia | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposContingencia](../src/services/wsremcarne.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremcarne | consultarTiposEstado | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposEstado](../src/services/wsremcarne.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsremcarne | consultarUltimoRemitoEmitido | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarUltimoRemitoEmitido](../src/services/wsremcarne.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsremcarne | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsremcarne.rs) |
| wsremcarne | emitirRemito | Typed | XSD · HTTP · write | No | Rustdoc | [EmitirRemito](../src/services/wsremcarne.rs) |
| wsremcarne | generarRemito | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarRemito](../src/services/wsremcarne.rs) |
| wsremcarne | generarRemitoImporte | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarRemitoImporte](../src/services/wsremcarne.rs) |
| wsremcarne | generarRemitoRecNoCateg | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarRemitoRecNoCateg](../src/services/wsremcarne.rs) |
| wsremcarne | generarRemitoRecNoCategImporte | Typed | XSD · HTTP · write | No | Rustdoc | [GenerarRemitoRecNoCategImporte](../src/services/wsremcarne.rs) |
| wsremcarne | informarContingencia | Typed | XSD · HTTP · write | No | Rustdoc | [InformarContingencia](../src/services/wsremcarne.rs) |
| wsremcarne | modificarViaje | Typed | XSD · HTTP · write | No | Rustdoc | [ModificarViaje](../src/services/wsremcarne.rs) |
| wsremcarne | registrarRecepcion | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarRecepcion](../src/services/wsremcarne.rs) |
| sire | anular | Typed | XSD · HTTP · write | No | Rustdoc | [Anular](../src/services/sire.rs) |
| sire | consultarCertificadoPorComprobante | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarCertificadoPorComprobante](../src/services/sire.rs) |
| sire | consultarCertificadoPorNumero | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarCertificadoPorNumero](../src/services/sire.rs) |
| sire | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/sire.rs) |
| sire | emitir | Typed | XSD · HTTP · write | No | Rustdoc | [Emitir](../src/services/sire.rs) |
| trabajo_f931 | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/trabajo_f931.rs) |
| trabajo_f931 | getDatosEmpleadorREPRO | Typed | XSD · HTTP · read | No | Rustdoc | [GetDatosEmpleadorRepro](../src/services/trabajo_f931.rs) |
| trabajo_f931 | getDeterminativa | Typed | XSD · HTTP · read | No | Rustdoc | [GetDeterminativa](../src/services/trabajo_f931.rs) |
| trabajo_f931 | getDeterminativaV2 | Typed | XSD · HTTP · read | No | Rustdoc | [GetDeterminativaV2](../src/services/trabajo_f931.rs) |
| trabajo_f931 | getRemEmpleado | Typed | XSD · HTTP · read | No | Rustdoc | [GetRemEmpleado](../src/services/trabajo_f931.rs) |
| trabajo_f931 | getRemEmpleadoV2 | Typed | XSD · HTTP · read | No | Rustdoc | [GetRemEmpleadoV2](../src/services/trabajo_f931.rs) |
| wdiautides | ActualizaDispositivo | Typed | XSD · HTTP · write | No | Rustdoc | [ActualizaDispositivo](../src/services/wdiautides.rs) |
| wdiautides | ConsultaContenedor | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaContenedor](../src/services/wdiautides.rs) |
| wdiautides | ConsultaDatosATA | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaDatosAta](../src/services/wdiautides.rs) |
| wdiautides | ConsultaDispositivo | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaDispositivo](../src/services/wdiautides.rs) |
| wdiautides | ConsultaPemaPadron | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaPemaPadron](../src/services/wdiautides.rs) |
| wdiautides | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wdiautides.rs) |
| wdiautides | InicioCargaSuelta | Typed | XSD · HTTP · write | No | Rustdoc | [InicioCargaSuelta](../src/services/wdiautides.rs) |
| wdiautides | NovedadDispositivo | Typed | XSD · HTTP · write | No | Rustdoc | [NovedadDispositivo](../src/services/wdiautides.rs) |
| wgesinv | AprobarDespacho | Typed | XSD · HTTP · write | No | Rustdoc | [AprobarDespacho](../src/services/wgesinv.rs) |
| wgesinv | AsignarEstadoVUCEA | Typed | XSD · HTTP · write | No | Rustdoc | [AsignarEstadoVucea](../src/services/wgesinv.rs) |
| wgesinv | ConsultaDespachosPendientes | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaDespachosPendientes](../src/services/wgesinv.rs) |
| wgesinv | ConsultaIdTransaccionDespacho | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaIdTransaccionDespacho](../src/services/wgesinv.rs) |
| wgesinv | ConsultaVUCEAPendientes | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaVuceaPendientes](../src/services/wgesinv.rs) |
| wgesinv | DenegarDespacho | Typed | XSD · HTTP · write | No | Rustdoc | [DenegarDespacho](../src/services/wgesinv.rs) |
| wgesinv | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgesinv.rs) |
| wgestabref | ConsultarFechaUltAct | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarFechaUltAct](../src/services/wgestabref.rs) |
| wgestabref | DocumentosVigentes | Typed | XSD · HTTP · read | No | Rustdoc | [DocumentosVigentes](../src/services/wgestabref.rs) |
| wgestabref | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgestabref.rs) |
| wgestabref | ListaArancel | Typed | XSD · HTTP · read | No | Rustdoc | [ListaArancel](../src/services/wgestabref.rs) |
| wgestabref | ListaDatoComplementario | Typed | XSD · HTTP · read | No | Rustdoc | [ListaDatoComplementario](../src/services/wgestabref.rs) |
| wgestabref | ListaDescripcion | Typed | XSD · HTTP · read | No | Rustdoc | [ListaDescripcion](../src/services/wgestabref.rs) |
| wgestabref | ListaDescripcionDecodificacion | Typed | XSD · HTTP · read | No | Rustdoc | [ListaDescripcionDecodificacion](../src/services/wgestabref.rs) |
| wgestabref | ListaEmpresas | Typed | XSD · HTTP · read | No | Rustdoc | [ListaEmpresas](../src/services/wgestabref.rs) |
| wgestabref | ListaLugaresOperativos | Typed | XSD · HTTP · read | No | Rustdoc | [ListaLugaresOperativos](../src/services/wgestabref.rs) |
| wgestabref | ListaPaisesAduanas | Typed | XSD · HTTP · read | No | Rustdoc | [ListaPaisesAduanas](../src/services/wgestabref.rs) |
| wgestabref | ListaTablasReferencia | Typed | XSD · HTTP · read | No | Rustdoc | [ListaTablasReferencia](../src/services/wgestabref.rs) |
| wgestabref | ListaTablasReferenciaServicio | Typed | XSD · HTTP · read | No | Rustdoc | [ListaTablasReferenciaServicio](../src/services/wgestabref.rs) |
| wgestabref | ListaVigencias | Typed | XSD · HTTP · read | No | Rustdoc | [ListaVigencias](../src/services/wgestabref.rs) |
| wconsdepfiel | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wconsdepfiel.rs) |
| wconsdepfiel | ListaEstado | Typed | XSD · HTTP · read | No | Rustdoc | [ListaEstado](../src/services/wconsdepfiel.rs) |
| wconsdepfiel | PndListaEndo | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaEndo](../src/services/wconsdepfiel.rs) |
| wgestiendaslibres | ArmarPack | Typed | XSD · HTTP · write | No | Rustdoc | [ArmarPack](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | CambiarCodigoProducto | Typed | XSD · HTTP · write | No | Rustdoc | [CambiarCodigoProducto](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | ConsultarDIFE | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDife](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | ConsultarMovimientos | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarMovimientos](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | ConsultarPack | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarPack](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | ConsultarStock | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarStock](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | DesarmarPack | Typed | XSD · HTTP · write | No | Rustdoc | [DesarmarPack](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | DestruirMercaderia | Typed | XSD · HTTP · write | No | Rustdoc | [DestruirMercaderia](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | DevolverMercaderia | Typed | XSD · HTTP · write | No | Rustdoc | [DevolverMercaderia](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | GetMovimiento | Typed | XSD · HTTP · read | No | Rustdoc | [GetMovimiento](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | IngresarMercaderia | Typed | XSD · HTTP · write | No | Rustdoc | [IngresarMercaderia](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | RegistrarJustificacionDIFE | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarJustificacionDife](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | RegistrarNotaDebitoCredito | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarNotaDebitoCredito](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | SalidaParticular | Typed | XSD · HTTP · write | No | Rustdoc | [SalidaParticular](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | TrasladarMercaderia | Typed | XSD · HTTP · write | No | Rustdoc | [TrasladarMercaderia](../src/services/wgestiendaslibres.rs) |
| wgestiendaslibres | VentaMercaderia | Typed | XSD · HTTP · write | No | Rustdoc | [VentaMercaderia](../src/services/wgestiendaslibres.rs) |
| wgesprecintosdepfis | ConsultaCemaPadron | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaCemaPadron](../src/services/wgesprecintosdepfis.rs) |
| wgesprecintosdepfis | ConsultarPrecintos | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarPrecintos](../src/services/wgesprecintosdepfis.rs) |
| wgesprecintosdepfis | ConsultarPrecintosPendientes | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarPrecintosPendientes](../src/services/wgesprecintosdepfis.rs) |
| wgesprecintosdepfis | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgesprecintosdepfis.rs) |
| wgesprecintosdepfis | InformarEstadoPrecintos | Typed | XSD · HTTP · write | No | Rustdoc | [InformarEstadoPrecintos](../src/services/wgesprecintosdepfis.rs) |
| wgesprecintosdepfis | IniciarMonitoreo | Typed | XSD · HTTP · write | No | Rustdoc | [IniciarMonitoreo](../src/services/wgesprecintosdepfis.rs) |
| wgesprecintosdepfis | NovedadPrecinto | Typed | XSD · HTTP · write | No | Rustdoc | [NovedadPrecinto](../src/services/wgesprecintosdepfis.rs) |
| wgesprecintosdepfis | TerminarMonitoreo | Typed | XSD · HTTP · write | No | Rustdoc | [TerminarMonitoreo](../src/services/wgesprecintosdepfis.rs) |
| wdigdepfiel | AvisoDigit | Typed | XSD · HTTP · write | No | Rustdoc | [AvisoDigit](../src/services/wdigdepfiel.rs) |
| wdigdepfiel | AvisoRecepAcept | Typed | XSD · HTTP · write | No | Rustdoc | [AvisoRecepAcept](../src/services/wdigdepfiel.rs) |
| wdigdepfiel | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wdigdepfiel.rs) |
| wutigopdeclaraciones | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wutigopdeclaraciones.rs) |
| wutigopdeclaraciones | ListaGOPBloqueos | Typed | XSD · HTTP · read | No | Rustdoc | [ListaGopBloqueos](../src/services/wutigopdeclaraciones.rs) |
| wutigopdeclaraciones | ListaGOPCancelaA | Typed | XSD · HTTP · read | No | Rustdoc | [ListaGopCancelaA](../src/services/wutigopdeclaraciones.rs) |
| wutigopdeclaraciones | ListaGOPCaratDeta | Typed | XSD · HTTP · read | No | Rustdoc | [ListaGopCaratDeta](../src/services/wutigopdeclaraciones.rs) |
| wutigopdeclaraciones | ListaGOPEstados | Typed | XSD · HTTP · read | No | Rustdoc | [ListaGopEstados](../src/services/wutigopdeclaraciones.rs) |
| wutigopdeclaraciones | ListaGOPItemsCancelados | Typed | XSD · HTTP · read | No | Rustdoc | [ListaGopItemsCancelados](../src/services/wutigopdeclaraciones.rs) |
| wutigopdeclaraciones | ListaGOPItemsDeta | Typed | XSD · HTTP · read | No | Rustdoc | [ListaGopItemsDeta](../src/services/wutigopdeclaraciones.rs) |
| wutigopdeclaraciones | ListaGOPLiquiDeta | Typed | XSD · HTTP · read | No | Rustdoc | [ListaGopLiquiDeta](../src/services/wutigopdeclaraciones.rs) |
| wutigopdeclaraciones | PndListaGOPDetallada | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaGopDetallada](../src/services/wutigopdeclaraciones.rs) |
| wutigopdeclaraciones | PndListaGOPEstados | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaGopEstados](../src/services/wutigopdeclaraciones.rs) |
| wdepmovimientos | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wdepmovimientos.rs) |
| wdepmovimientos | WdepIngresos | Typed | XSD · HTTP · write | No | Rustdoc | [WdepIngresos](../src/services/wdepmovimientos.rs) |
| wdepmovimientos | WdepListaTitulosPorContenedor | Typed | XSD · HTTP · read | No | Rustdoc | [WdepListaTitulosPorContenedor](../src/services/wdepmovimientos.rs) |
| wdepmovimientos | WdepListarRutas | Typed | XSD · HTTP · read | No | Rustdoc | [WdepListarRutas](../src/services/wdepmovimientos.rs) |
| wdepmovimientos | WdepSalidas | Typed | XSD · HTTP · write | No | Rustdoc | [WdepSalidas](../src/services/wdepmovimientos.rs) |
| wdepmovimientos | WdepSalidasPorMT | Typed | XSD · HTTP · write | No | Rustdoc | [WdepSalidasPorMt](../src/services/wdepmovimientos.rs) |
| wenysa | CargaDatosVehiculo | Typed | XSD · HTTP · write | No | Rustdoc | [CargaDatosVehiculo](../src/services/wenysa.rs) |
| wenysa | CargaEventoEntradaSalida | Typed | XSD · HTTP · write | No | Rustdoc | [CargaEventoEntradaSalida](../src/services/wenysa.rs) |
| wenysa | ConsultaDatosVehiculo | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaDatosVehiculo](../src/services/wenysa.rs) |
| wenysa | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wenysa.rs) |
| wenysa | GetVersion | Typed | XSD · HTTP · read | Pass | Rustdoc | [GetVersion](../src/services/wenysa.rs) |
| wenysa | NotificaSalidaObservada | Typed | XSD · HTTP · write | No | Rustdoc | [NotificaSalidaObservada](../src/services/wenysa.rs) |
| wssv | ListarAlarmas | Typed | XSD · HTTP · read | No | Rustdoc | [ListarAlarmas](../src/services/wssv.rs) |
| wssv | ListarTraslado | Typed | XSD · HTTP · read | No | Rustdoc | [ListarTraslado](../src/services/wssv.rs) |
| wssv | ListarTrasladosActivos | Typed | XSD · HTTP · read | No | Rustdoc | [ListarTrasladosActivos](../src/services/wssv.rs) |
| wssv | Reporte | Typed | XSD · HTTP · write | No | Rustdoc | [Reporte](../src/services/wssv.rs) |
| wssv | TrasladoBegin | Typed | XSD · HTTP · write | No | Rustdoc | [TrasladoBegin](../src/services/wssv.rs) |
| wssv | TrasladoEnd | Typed | XSD · HTTP · write | No | Rustdoc | [TrasladoEnd](../src/services/wssv.rs) |
| wssv | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wssv.rs) |
| wconsdeclaracion | BloqueosIntervenciones | Typed | XSD · HTTP · read | No | Rustdoc | [BloqueosIntervenciones](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | BloqueosLista | Typed | XSD · HTTP · read | No | Rustdoc | [BloqueosLista](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | ConsultarBloqueosSEDI | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarBloqueosSedi](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | ConsultarCancelacionDetallada | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarCancelacionDetallada](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | ConsultarDenunciasDetallada | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDenunciasDetallada](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DestinacionesExpoCumplidasLista | Typed | XSD · HTTP · read | No | Rustdoc | [DestinacionesExpoCumplidasLista](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaBultos | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaBultos](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaCaratula | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaCaratula](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaCaratulaOfic | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaCaratulaOfic](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaDocumentos | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaDocumentos](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaEstado | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaEstado](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaItems | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaItems](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaLiquidacionItems | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaLiquidacionItems](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaLiquidaciones | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaLiquidaciones](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaLiquidacionesBoletas | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaLiquidacionesBoletas](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaLiquidacionesBoletasDetalle | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaLiquidacionesBoletasDetalle](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaLiquidacionesDetalle | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaLiquidacionesDetalle](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaLiquidacionesGarantias | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaLiquidacionesGarantias](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaLiquidacionesGarantiasDetalle | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaLiquidacionesGarantiasDetalle](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaListaDeclaraciones | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaListaDeclaraciones](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaOtrosDatos | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaOtrosDatos](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaSubitem | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaSubitem](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaSubitemOfic | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaSubitemOfic](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | DetalladaTituloTransporte | Typed | XSD · HTTP · read | No | Rustdoc | [DetalladaTituloTransporte](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | Intervencion3OrgDetalle | Typed | XSD · HTTP · read | No | Rustdoc | [Intervencion3OrgDetalle](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | Intervenciones3OrgLista | Typed | XSD · HTTP · read | No | Rustdoc | [Intervenciones3OrgLista](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | PENListaNovedades | Typed | XSD · HTTP · read | No | Rustdoc | [PenListaNovedades](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | SimiDjaiCancelaciones | Typed | XSD · HTTP · read | No | Rustdoc | [SimiDjaiCancelaciones](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | SimiDjaiItems | Typed | XSD · HTTP · read | No | Rustdoc | [SimiDjaiItems](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | SimiDjaiListaDeclaraciones | Typed | XSD · HTTP · read | No | Rustdoc | [SimiDjaiListaDeclaraciones](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | SimiDjaiSubitems | Typed | XSD · HTTP · read | No | Rustdoc | [SimiDjaiSubitems](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | SuspensivasCancelaciones | Typed | XSD · HTTP · read | No | Rustdoc | [SuspensivasCancelaciones](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | SuspensivasItems | Typed | XSD · HTTP · read | No | Rustdoc | [SuspensivasItems](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | SuspensivasListaDeclaraciones | Typed | XSD · HTTP · read | No | Rustdoc | [SuspensivasListaDeclaraciones](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | SuspensivasSubitems | Typed | XSD · HTTP · read | No | Rustdoc | [SuspensivasSubitems](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | ZonaFrancaCanceladasPorDecla | Typed | XSD · HTTP · read | No | Rustdoc | [ZonaFrancaCanceladasPorDecla](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | ZonaFrancaItems | Typed | XSD · HTTP · read | No | Rustdoc | [ZonaFrancaItems](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | ZonaFrancaListaDeclaraciones | Typed | XSD · HTTP · read | No | Rustdoc | [ZonaFrancaListaDeclaraciones](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | ZonaFrancaQueCancelanDecla | Typed | XSD · HTTP · read | No | Rustdoc | [ZonaFrancaQueCancelanDecla](../src/services/wconsdeclaracion.rs) |
| wconsdeclaracion | ZonaFrancaSubitems | Typed | XSD · HTTP · read | No | Rustdoc | [ZonaFrancaSubitems](../src/services/wconsdeclaracion.rs) |
| wconsrecaudacion | BeneficiosExpoDestinaciones | Typed | XSD · HTTP · read | No | Rustdoc | [BeneficiosExpoDestinaciones](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | BeneficiosExpoDetalle | Typed | XSD · HTTP · read | No | Rustdoc | [BeneficiosExpoDetalle](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | BeneficiosExpoDevoluciones | Typed | XSD · HTTP · read | No | Rustdoc | [BeneficiosExpoDevoluciones](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | BeneficiosExpoRequisitos | Typed | XSD · HTTP · read | No | Rustdoc | [BeneficiosExpoRequisitos](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | ConsultarCumpCtrlDivisaXEst | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarCumpCtrlDivisaXEst](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | ConsultarResultadoValoracion | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarResultadoValoracion](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | ConsultarVepXDestinacion | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarVepXDestinacion](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | ConsultarVepXFechaCumplido | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarVepXFechaCumplido](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | ConsultarVepXFechaPago | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarVepXFechaPago](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | ConsultarVepXLiqManual | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarVepXLiqManual](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | CtrlDivDestInformadaLista | Typed | XSD · HTTP · read | No | Rustdoc | [CtrlDivDestInformadaLista](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | DepAfecPorBoleta | Typed | XSD · HTTP · read | No | Rustdoc | [DepAfecPorBoleta](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | DepAfecPorBoletaDetalle | Typed | XSD · HTTP · read | No | Rustdoc | [DepAfecPorBoletaDetalle](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | DepAfecPorFecha | Typed | XSD · HTTP · read | No | Rustdoc | [DepAfecPorFecha](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | DepAfecPorFechaDetalle | Typed | XSD · HTTP · read | No | Rustdoc | [DepAfecPorFechaDetalle](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | DepAfecPorSaldo | Typed | XSD · HTTP · read | No | Rustdoc | [DepAfecPorSaldo](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | DepAfecPorSaldoDetalle | Typed | XSD · HTTP · read | No | Rustdoc | [DepAfecPorSaldoDetalle](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | GarantiasAfectaciones | Typed | XSD · HTTP · read | No | Rustdoc | [GarantiasAfectaciones](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | GarantiasLista | Typed | XSD · HTTP · read | No | Rustdoc | [GarantiasLista](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | LiqManualesDetallePago | Typed | XSD · HTTP · read | No | Rustdoc | [LiqManualesDetallePago](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | LiqManualesLista | Typed | XSD · HTTP · read | No | Rustdoc | [LiqManualesLista](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | LiquidacionesLista | Typed | XSD · HTTP · read | No | Rustdoc | [LiquidacionesLista](../src/services/wconsrecaudacion.rs) |
| wconsrecaudacion | LiquidacionesOperAsociadas | Typed | XSD · HTTP · read | No | Rustdoc | [LiquidacionesOperAsociadas](../src/services/wconsrecaudacion.rs) |
| wconscuit | ConsultarBenefExpoDet | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarBenefExpoDet](../src/services/wconscuit.rs) |
| wconscuit | ConsultarBenefExpoTot | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarBenefExpoTot](../src/services/wconscuit.rs) |
| wconscuit | ConsultarDeudaAduaNoVencEnc | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDeudaAduaNoVencEnc](../src/services/wconscuit.rs) |
| wconscuit | ConsultarDeudaAduaVencEnc | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDeudaAduaVencEnc](../src/services/wconscuit.rs) |
| wconscuit | ConsultarDeudaAduaVencExcPag | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDeudaAduaVencExcPag](../src/services/wconscuit.rs) |
| wconscuit | ConsultarDeudaAduaVencImpPmf | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDeudaAduaVencImpPmf](../src/services/wconscuit.rs) |
| wconscuit | ConsultarDeudores | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDeudores](../src/services/wconscuit.rs) |
| wconscuit | ConsultarHabilitRegCVDI | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarHabilitRegCvdi](../src/services/wconscuit.rs) |
| wconscuit | ConsultarSanciones | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarSanciones](../src/services/wconscuit.rs) |
| wconscuit | ConsultarTransfCbuExpoDet | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarTransfCbuExpoDet](../src/services/wconscuit.rs) |
| wconscuit | ConsultarTransfCbuExpoList | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarTransfCbuExpoList](../src/services/wconscuit.rs) |
| wconscuit | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wconscuit.rs) |
| wconscuit | DummyTestConnection | Typed | XSD · HTTP · read | No | Rustdoc | [DummyTestConnection](../src/services/wconscuit.rs) |
| wconsdepositariofiel | ConsultarDevPendRpta | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDevPendRpta](../src/services/wconsdepositariofiel.rs) |
| wconsdepositariofiel | ConsultarDocNoDigitalizada | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDocNoDigitalizada](../src/services/wconsdepositariofiel.rs) |
| wconsdepositariofiel | ConsultarDocPendienteRpta | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDocPendienteRpta](../src/services/wconsdepositariofiel.rs) |
| wconsdepositariofiel | ConsultarEstadoDelLegajo | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarEstadoDelLegajo](../src/services/wconsdepositariofiel.rs) |
| wconsdepositariofiel | ConsultarHistorialDelLegajo | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarHistorialDelLegajo](../src/services/wconsdepositariofiel.rs) |
| wconsdepositariofiel | ConsultarLegajoRatificacion | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarLegajoRatificacion](../src/services/wconsdepositariofiel.rs) |
| wconsdepositariofiel | ConsultarLegajosPorInhabilitar | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarLegajosPorInhabilitar](../src/services/wconsdepositariofiel.rs) |
| wconsdepositariofiel | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wconsdepositariofiel.rs) |
| wconsdepositariofiel | DummyTestConnection | Typed | XSD · HTTP · read | No | Rustdoc | [DummyTestConnection](../src/services/wconsdepositariofiel.rs) |
| wgescomunicacionembarque | AnularCOEM | Typed | XSD · HTTP · write | No | Rustdoc | [AnularCoem](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | AnularCaratula | Typed | XSD · HTTP · write | No | Rustdoc | [AnularCaratula](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | AnularSolicitud | Typed | XSD · HTTP · write | No | Rustdoc | [AnularSolicitud](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | CerrarCOEM | Typed | XSD · HTTP · write | No | Rustdoc | [CerrarCoem](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | RectificarCOEM | Typed | XSD · HTTP · write | No | Rustdoc | [RectificarCoem](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | RectificarCaratula | Typed | XSD · HTTP · write | No | Rustdoc | [RectificarCaratula](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | RegistrarCOEM | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarCoem](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | RegistrarCaratula | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarCaratula](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | SolicitarAnulacionCOEM | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarAnulacionCoem](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | SolicitarCambioBuque | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarCambioBuque](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | SolicitarCambioFechas | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarCambioFechas](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | SolicitarCambioLOT | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarCambioLot](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | SolicitarCierreCargaContoBulto | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarCierreCargaContoBulto](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | SolicitarCierreCargaGranel | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarCierreCargaGranel](../src/services/wgescomunicacionembarque.rs) |
| wgescomunicacionembarque | SolicitarNoABordo | Typed | XSD · HTTP · write | No | Rustdoc | [SolicitarNoABordo](../src/services/wgescomunicacionembarque.rs) |
| wconscomunicacionembarque | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wconscomunicacionembarque.rs) |
| wconscomunicacionembarque | DummyTestConnection | Typed | XSD · HTTP · read | No | Rustdoc | [DummyTestConnection](../src/services/wconscomunicacionembarque.rs) |
| wconscomunicacionembarque | DummyTestConnectionOrg | Typed | XSD · HTTP · read | No | Rustdoc | [DummyTestConnectionOrg](../src/services/wconscomunicacionembarque.rs) |
| wconscomunicacionembarque | ObtenerConsultaEstadosCOEM | Typed | XSD · HTTP · read | No | Rustdoc | [ObtenerConsultaEstadosCoem](../src/services/wconscomunicacionembarque.rs) |
| wconscomunicacionembarque | ObtenerConsultaNoAbordo | Typed | XSD · HTTP · read | No | Rustdoc | [ObtenerConsultaNoAbordo](../src/services/wconscomunicacionembarque.rs) |
| wconscomunicacionembarque | ObtenerConsultaSolicitudes | Typed | XSD · HTTP · read | No | Rustdoc | [ObtenerConsultaSolicitudes](../src/services/wconscomunicacionembarque.rs) |
| wutidestinaciones | ConsultaDesconsolidacion | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaDesconsolidacion](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ConsultaPorContenedor | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaPorContenedor](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ConsultaPorNroSalida | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultaPorNroSalida](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaContenedoresExpo | Typed | XSD · HTTP · write | No | Rustdoc | [ListaContenedoresExpo](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaDepositos | Typed | XSD · HTTP · write | No | Rustdoc | [ListaDepositos](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaDetallada | Typed | XSD · HTTP · write | No | Rustdoc | [ListaDetallada](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaSumaria | Typed | XSD · HTTP · write | No | Rustdoc | [ListaSumaria](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaSumariaContenedores | Typed | XSD · HTTP · write | No | Rustdoc | [ListaSumariaContenedores](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaSumariaLineaMercaderia | Typed | XSD · HTTP · write | No | Rustdoc | [ListaSumariaLineaMercaderia](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaSumariaNoRel | Typed | XSD · HTTP · write | No | Rustdoc | [ListaSumariaNoRel](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaSumariaNroVuelo | Typed | XSD · HTTP · read | No | Rustdoc | [ListaSumariaNroVuelo](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaSumariaSoloCaratula | Typed | XSD · HTTP · write | No | Rustdoc | [ListaSumariaSoloCaratula](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaSumariaTitulos | Typed | XSD · HTTP · write | No | Rustdoc | [ListaSumariaTitulos](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | ListaTitulo | Typed | XSD · HTTP · write | No | Rustdoc | [ListaTitulo](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaContenedores | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaContenedores](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaContenedoresConFecha | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaContenedoresConFecha](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaDeposito | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaDeposito](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaDepositoConFecha | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaDepositoConFecha](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaDetallada | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaDetallada](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaDetalladaConFecha | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaDetalladaConFecha](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaSumaria | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaSumaria](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaSumariaConFecha | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaSumariaConFecha](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaTitulos | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaTitulos](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | PndListaTitulosConFecha | Typed | XSD · HTTP · read | No | Rustdoc | [PndListaTitulosConFecha](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | listaDestinacionesPorArribar | Typed | XSD · HTTP · read | No | Rustdoc | [ListaDestinacionesPorArribar](../src/services/wutidestinaciones.rs) |
| wutidestinaciones | listaPemaPorMedioTransporte | Typed | XSD · HTTP · read | No | Rustdoc | [ListaPemaPorMedioTransporte](../src/services/wutidestinaciones.rs) |
| wsfecred | aceptarFECred | Typed | XSD · HTTP · write | No | Rustdoc | [AceptarFeCred](../src/services/wsfecred.rs) |
| wsfecred | consultarComprobantes | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarComprobantes](../src/services/wsfecred.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecred | consultarCtaCte | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCtaCte](../src/services/wsfecred.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecred | consultarCtasCtes | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCtasCtes](../src/services/wsfecred.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecred | consultarCuentasEnAgtDptoCltv | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarCuentasEnAgtDptoCltv](../src/services/wsfecred.rs) |
| wsfecred | consultarFacturasAgtDptoCltv | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarFacturasAgtDptoCltv](../src/services/wsfecred.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecred | consultarHistorialEstadosComprobante | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarHistorialEstadosComprobante](../src/services/wsfecred.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecred | consultarHistorialEstadosCtaCte | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarHistorialEstadosCtaCte](../src/services/wsfecred.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecred | consultarMontoObligadoRecepcion | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarMontoObligadoRecepcion](../src/services/wsfecred.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecred | consultarObligadoRecepcion | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarObligadoRecepcion](../src/services/wsfecred.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecred | consultarTiposAjustesOperacion | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposAjustesOperacion](../src/services/wsfecred.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfecred | consultarTiposFormasCancelacion | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposFormasCancelacion](../src/services/wsfecred.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfecred | consultarTiposMotivosRechazo | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposMotivosRechazo](../src/services/wsfecred.rs) · [Authenticated](verification.md#additional-read-only-checks) |
| wsfecred | consultarTiposRetenciones | Typed | XSD · HTTP · read | Pass | Rustdoc | [ConsultarTiposRetenciones](../src/services/wsfecred.rs) · [Authenticated](verification.md#expanded-catalog-results) |
| wsfecred | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsfecred.rs) |
| wsfecred | informarCancelacionTotalFECred | Typed | XSD · HTTP · write | No | Rustdoc | [InformarCancelacionTotalFeCred](../src/services/wsfecred.rs) |
| wsfecred | informarFacturaAgtDptoCltv | Typed | XSD · HTTP · write | No | Rustdoc | [InformarFacturaAgtDptoCltv](../src/services/wsfecred.rs) |
| wsfecred | modificarOpcionTransferencia | Typed | XSD · HTTP · write | No | Rustdoc | [ModificarOpcionTransferencia](../src/services/wsfecred.rs) |
| wsfecred | obtenerRemitos | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ObtenerRemitos](../src/services/wsfecred.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecred | rechazarFECred | Typed | XSD · HTTP · write | No | Rustdoc | [RechazarFeCred](../src/services/wsfecred.rs) |
| wsfecred | rechazarNotaDC | Typed | XSD · HTTP · write | No | Rustdoc | [RechazarNotaDc](../src/services/wsfecred.rs) |
| wsfecredsca | confirmarRecepcionFacturas | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmarRecepcionFacturas](../src/services/wsfecredsca.rs) |
| wsfecredsca | consultarFacturasAceptadas | Typed | XSD · HTTP · write | No | Rustdoc | [ConsultarFacturasAceptadas](../src/services/wsfecredsca.rs) |
| wsfecredsca | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsfecredsca.rs) |
| wsfecredagente | altaCuentasAgente | Typed | XSD · HTTP · write | No | Rustdoc | [AltaCuentasAgente](../src/services/wsfecredagente.rs) |
| wsfecredagente | bajaCuentasAgente | Typed | XSD · HTTP · write | No | Rustdoc | [BajaCuentasAgente](../src/services/wsfecredagente.rs) |
| wsfecredagente | confirmarFacturasInformadas | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmarFacturasInformadas](../src/services/wsfecredagente.rs) |
| wsfecredagente | consultarCuentasAgente | Typed | XSD · HTTP · read | Synthetic check | Rustdoc | [ConsultarCuentasAgente](../src/services/wsfecredagente.rs) · [Synthetic lookup](verification.md#synthetic-lookups) |
| wsfecredagente | consultarFacturasInformadas | Typed | XSD · HTTP · write | No | Rustdoc | [ConsultarFacturasInformadas](../src/services/wsfecredagente.rs) |
| wsfecredagente | dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wsfecredagente.rs) |
| wsfecredagente | obtenerCuitsEmisores | No | No | No | Gap | Declared by portType only. No SOAP binding. |
| wsfecredagente | obtenerMotivosRechazo | Typed | XSD · HTTP · read | Catalog not validated | Rustdoc | [ObtenerMotivosRechazo](../src/services/wsfecredagente.rs) · [Catalog check](verification.md#additional-read-only-checks) |
| wgescouparticulares | ConfirmarEnvio | Typed | XSD · HTTP · write | No | Rustdoc | [ConfirmarEnvio](../src/services/wgescouparticulares.rs) |
| wgescouparticulares | ConsultarDomicilioFiscalyCupo | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarDomicilioFiscalyCupo](../src/services/wgescouparticulares.rs) |
| wgescouparticulares | ConsultarEnvioNoConfirmado | Typed | XSD · HTTP · read | No | Rustdoc | [ConsultarEnvioNoConfirmado](../src/services/wgescouparticulares.rs) |
| wgescouparticulares | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgescouparticulares.rs) |
| wgesinfantiataxffm | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgesinfantiataxffm.rs) |
| wgesinfantiataxffm | InfAntIataXFFM | Typed | XSD · HTTP · write | No | Rustdoc | [InfAntIataXffm](../src/services/wgesinfantiataxffm.rs) |
| wgesinfantiataxfhl | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgesinfantiataxfhl.rs) |
| wgesinfantiataxfhl | InfAntIataXFHL | Typed | XSD · HTTP · write | No | Rustdoc | [InfAntIataXfhl](../src/services/wgesinfantiataxfhl.rs) |
| wgesinfantiataxfwb | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgesinfantiataxfwb.rs) |
| wgesinfantiataxfwb | InfAntIataXFWB | Typed | XSD · HTTP · write | No | Rustdoc | [InfAntIataXfwb](../src/services/wgesinfantiataxfwb.rs) |
| wgesinfantiataxfzb | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgesinfantiataxfzb.rs) |
| wgesinfantiataxfzb | InfAntIataXFZB | Typed | XSD · HTTP · write | No | Rustdoc | [InfAntIataXfzb](../src/services/wgesinfantiataxfzb.rs) |
| wgesinformacionanticipada | CerrarViaje | Typed | XSD · HTTP · write | No | Rustdoc | [CerrarViaje](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | Dummy | Typed | XSD · HTTP · read | Pass | Rustdoc | [Dummy](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | EliminarPeboMGC | Typed | XSD · HTTP · write | No | Rustdoc | [EliminarPeboMgc](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | EliminarTitulosCbc | Typed | XSD · HTTP · write | No | Rustdoc | [EliminarTitulosCbc](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | EliminarTitulosDesconsolidador | Typed | XSD · HTTP · write | No | Rustdoc | [EliminarTitulosDesconsolidador](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | RectificarTitulosCbc | Typed | XSD · HTTP · write | No | Rustdoc | [RectificarTitulosCbc](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | RectificarTitulosDesconsolidador | Typed | XSD · HTTP · write | No | Rustdoc | [RectificarTitulosDesconsolidador](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | RectificarViaje | Typed | XSD · HTTP · write | No | Rustdoc | [RectificarViaje](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | RegistrarPeboMGC | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarPeboMgc](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | RegistrarTitulosCbc | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarTitulosCbc](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | RegistrarTitulosDesconsolidador | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarTitulosDesconsolidador](../src/services/wgesinformacionanticipada.rs) |
| wgesinformacionanticipada | RegistrarViaje | Typed | XSD · HTTP · write | No | Rustdoc | [RegistrarViaje](../src/services/wgesinformacionanticipada.rs) |

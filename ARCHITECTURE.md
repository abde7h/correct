# Arquitectura maestra de Nítido

Nítido es una aplicación de escritorio para macOS y Windows que transforma texto seleccionado en español de España. Tauri v2 y Rust controlan todo lo que puede alterar foco, teclado o portapapeles; React solo presenta estado; un backend propio protege credenciales, identidad, cuota y acceso a proveedores de IA.

## Ruta de lectura

1. Leer `openspec/changes/nitido/proposal.md` para alcance y gates.
2. Leer los `openspec/changes/nitido/specs/*/spec.md` para contratos normativos.
3. Consultar este documento para límites y flujo técnico.
4. Ejecutar `TASKS.md` aplicando `DEFINITION_OF_DONE.md` y controlando `RISKS.md`.
5. Resolver únicamente las decisiones vigentes de `PREGUNTAS_ABIERTAS.md`.

## Límites del sistema

| Módulo | Ruta prevista | Responsabilidad | No debe hacer |
|---|---|---|---|
| Spike nativo desechable | `tools/native-spike/{src,evidence}/` | Probar atajo, captura, reemplazo, restauración, foco y teclado en cinco aplicaciones por SO | Graduar adaptadores experimentales directamente a producto |
| Núcleo de escritorio | `apps/desktop/src-tauri/src/workflow/` | Máquina de estados, generaciones, cancelación y validación de acciones | Delegar autoridad de foco o teclado al DOM |
| Puertos nativos | `apps/desktop/src-tauri/src/ports/` | Contratos de portapapeles, captura, reemplazo, ventana, atajo y eventos | Contener decisiones específicas de proveedor de IA |
| Adaptadores de plataforma | `apps/desktop/src-tauri/src/platform/{macos,windows}/` | Accessibility APIs en macOS, entrada no elevada en Windows, foco, cursor y área útil | Compartir una falsa abstracción cuando los SO difieren |
| Capacidades Tauri | `apps/desktop/src-tauri/capabilities/{macos,windows}.json` | ACL explícita y de mínimo privilegio por plataforma | Conceder permisos globales por comodidad |
| Overlay React | `apps/desktop/src/overlay/` | Renderizar carga, streams, resultados, estados terminales y marcas de corrección | Capturar las teclas críticas o decidir reemplazos |
| Ajustes | `apps/desktop/src/settings/` | Atajo configurable, preferencias y estados de persistencia | Reportar como guardado un cambio fallido |
| Historial local | `apps/desktop/src/history/` | Historial Pro opt-in, exclusivamente local y sujeto a política aprobada | Sincronizar texto o borrarlo al perder Pro |
| Contratos compartidos | `apps/desktop/src/contracts/` y `contracts/` | Eventos tipados, intents, payloads, errores y versión del prompt | Importar SDKs de proveedores |
| Proxy propio | `services/proxy/{domain,ports,adapters}/` | Sesión, entitlement, cuota, validación, cache autorizada, streaming condicionado por entitlement y cancelación | Exponer claves, crear historial de texto o confiar en cuota del cliente |
| Pruebas y evidencia | `tests/{contract,platform}/`, `evidence/{phase-1,release}/` | Probar contratos y conservar receipts verificables por SO | Sustituir evidencia real por mocks en gates de plataforma |
| Entrega | `.github/workflows/{ci,release}.yml` | Gates duales, artefactos, firma y notarización | Declarar release con evidencia de un solo SO |

## Contratos entre límites

### Rust y UI

Rust emite eventos tipados con `requestId`, `generation`, `outputKind`, estado y payload no sensible. React envía intents como mostrar, alternar, copiar, aceptar o cancelar; Rust comprueba que el intent sea válido para el estado, la generación y el entitlement actuales antes de actuar.

Las teclas son contrato nativo: `Enter` acepta siempre corregido, `Shift+Enter` acepta mejorado cuando está disponible y autorizado, `Cmd/Ctrl+C` copia sin reemplazar, `Escape` cancela y cierra, y `Tab` cambia únicamente el foco visual o preview. `Tab` no cambia la acción fija de `Enter`. La UI puede ofrecer acciones equivalentes con ratón, pero no se convierte en autoridad.

### Cliente y proxy

- `POST /v1/transformations` valida sesión, input, entitlement y cuota antes de cache o proveedor. Free solicita y transmite solo `corrected`; los requests con entitlement mejorado solicitan y transmiten `corrected` e `improved` en paralelo.
- `POST /v1/transformations/{requestId}/cancel` es idempotente y cancela todos los streams solicitados asociados.
- Los eventos distinguen inicio, chunk, completado y error por salida; un resultado solo es aceptable tras `completed`.
- Los errores usan códigos estables y no exponen stack, credenciales, texto fuente ni salida.
- El proxy es autoridad de cuota. Free tiene exactamente 10 correcciones diarias en modo corregido, sin caducidad. Pro es ilimitado e incluye mejorado, tono e historial local.
- La forma concreta de sesión, proveedores, hosting y billing sigue siendo una decisión humana; los puertos y fakes permiten avanzar sin seleccionar vendor.

### Proxy y proveedor de IA

Los adaptadores reciben prompt versionado, locale `es-ES`, modo y tono permitido. Corregido conserva vocabulario, estilo, orden, información y registro; mejorado aumenta claridad sin inventar hechos y conserva voz y formalidad. Las credenciales solo existen en configuración protegida del backend.

## Flujo completo

```text
Atajo global
  -> Rust crea requestId/generation
  -> transacción de captura
  -> proxy valida sesión, entitlement, cuota e input
  -> corrected stream [|| improved stream si entitlement lo permite]
  -> Rust descarta eventos obsoletos
  -> React dibuja overlay no activable junto al cursor
  -> Rust recibe tecla nativa
  -> copiar explícitamente o transacción de reemplazo
  -> restore the clipboard only when its write marker exactly matches Nítido's recorded post-write marker
  -> cerrar overlay y volver a Idle
```

1. El atajo configurable llega a Rust aunque el overlay esté cerrado.
2. Rust rechaza invocaciones inválidas, crea una nueva `generation` y cancela cualquier operación anterior.
3. Capture snapshots the complete clipboard, then the native platform port dispatches Copy under a port-owned operation token and observes markers approximately every 50 ms for up to 10 attempts. Markers prove write order, not who wrote or which Copy caused it.
4. The port returns a platform-evidenced receipt binding the observed write to the operation token and intended source application. Only attributed text may reach the proxy or replacement workflow. Competing or ambiguous writes are preserved as `capture_ambiguity`; after the poll window, capture remains open until cancellation plus quiescence is proved or an attributed late completion is safely drained under marker guards. Any unavailable proof blocks proxy/replacement and fails Phase 1.
5. El texto válido se envía al proxy. Free inicia solo `corrected`; cuando el entitlement lo permite, `corrected` e `improved` se inician en paralelo y progresan de forma independiente.
6. El overlay precreado se coloca cerca del cursor, mide 560 px de ancho, limita su contenido al 70 % de pantalla y corrige bordes sin activar ni robar foco.
7. React muestra skeleton y líneas para los streams autorizados. En requests duales, un fallo no inutiliza el stream hermano; ningún chunk parcial puede aceptarse.
8. Rust interpreta la acción nativa. Copiar es un cambio de portapapeles autorizado y no reemplaza. Aceptar inicia reemplazo transaccional.
9. Replacement snapshots the complete clipboard before writing, records the platform marker after Nítido writes the completed result, simulates Paste, and waits only the required bounded interval. Cleanup restores only on an exact current-marker match plus all other transaction guards. Any later write, including identical content, has a different marker and is preserved.
10. Rust cierra o actualiza el overlay y vuelve a `Idle` sin alterar el foco de la aplicación origen.

## Máquina de estados nativa

```text
Idle -> Capturing -> Requesting -> Presenting -> Replacing -> Idle
                     |              |             |
                     +----------> Cancelling -----+
                     +----------> Error ----------> Idle
```

- Cada transición está allowlisted; intents imposibles fallan cerrados.
- Un nuevo atajo o `Escape` incrementa `generation`, aborta todos los streams solicitados y evita reemplazos posteriores.
- Todo evento cuya pareja `requestId/generation` no sea la activa es obsoleto y se ignora.
- Los streams pueden terminar de forma independiente; solo `completed` habilita selección o reemplazo.
- Cancelar no persiste historial, no consume una salida incompleta y no deja el portapapeles modificado.
- Clipboard preservation is stronger than functional success: every capture or replacement exit runs RAII/`Drop` and `finally`-equivalent cleanup, but restoration authority comes only from an exact platform write-marker match plus the remaining transaction guards. Capture attribution is separate and requires a platform receipt tied to the source application and Copy operation. Missing or ambiguous attribution, markers, or quiescence preserve the current clipboard, block proxy/replacement, record the limitation, and fail Phase 1.

## Estado visual cerrado

La identidad Galerada usa tinta `#1A1A1F`, papel `#FCFCFA`, grafito `#6E6E78`, regla `#E4E4E0`, corrección `#1F6F6B` y mejora `#6D5BD0`. El texto usa Newsreader; la interfaz, Instrument Sans; atajos y marcas, Geist Mono. Las líneas cambiadas reciben marcas discretas en margen izquierdo y el hover de una palabra cambiada explica el motivo, sin subrayado rojo ni burbujas de alarma.

La entrada combina `translateY(8px)` y opacidad durante 180 ms; el stream aparece palabra a palabra; el modo elegido muestra un flash de 120 ms. `prefers-reduced-motion` elimina o reduce estas transiciones. Los estados en español incluyen carga/streaming, sin selección, sin conexión, límite, texto demasiado largo, permiso macOS ausente, cancelación, error de transformación, fallo parcial, entitlement indeterminado y fallo de estado local.

## Persistencia y privacidad

| Dato | Ubicación | Regla |
|---|---|---|
| Preferencias y atajo | Store local de preferencias | Sin texto seleccionado; escritura atómica; último valor válido permanece activo |
| Sesión/entitlement | Almacén protegido por el SO | Nunca `localStorage`; mínimo material recuperable |
| Historial Pro | Store local separado y opt-in | Solo aceptados; nunca cancelados; política de retención/protección pendiente |
| Texto y outputs en tránsito | Memoria de cliente/proxy/proveedor | No log, no telemetría de contenido, no historial servidor |
| Cache opcional | Backend | Solo tras política aprobada; clave HMAC secreta de fuente, locale, modo/tono, versión de prompt y ruta; cuota siempre antes del hit |
| Credenciales de proveedor | Secret store del backend | Nunca se incluyen en binario, tráfico directo o logs de cliente |

La observabilidad registra IDs opacos, fase, duración, código de error, bytes y resultado de gate, nunca texto, prompts completos, outputs, tokens de sesión ni secretos. HTTPS, validación por allowlist, rate limiting, autorización y redacción son requisitos del proxy.

## Diferencias de plataforma

| Tema | macOS | Windows |
|---|---|---|
| Presencia | Menu bar, sin Dock | System tray |
| Permisos | Comprobar Accessibility antes de capturar; guía si falta | Operación normal como usuario estándar, sin elevación |
| Overlay | Ventana precreada, no focusable y always-on-top; probar que no se activa | Ventana no activable; probar que no roba foco |
| Entrada | APIs de accesibilidad/eventos permitidas | Integración de entrada compatible con usuario no elevado |
| Distribución | Firma, notarización e instalación limpia | Instalador; política de firma aprobada y validada si exige firma |
| Evidencia | Cinco apps heterogéneas y receipts de release en hardware/runner macOS | Cinco apps heterogéneas y receipts de release en Windows estándar |

Linux y mobile están fuera de alcance. El comportamiento compartido vive en `workflow/` y `ports/`; lo específico permanece en `platform/macos/` o `platform/windows/`.

## Arquitectura de distribución

La aplicación se construye por SO con versiones y dependencias fijadas. CI ejecuta pruebas Rust, TypeScript y contratos, pero los gates de plataforma exigen receipts reales. Release produce artefactos macOS firmados/notarizados y artefactos Windows conforme a la política de firma aprobada. El backend se despliega mediante un adaptador de runtime todavía no elegido, con configuración validada al arrancar, TLS, health/readiness checks y rollback al artefacto anterior.

El tracker `feat/nitido` es draft/no-merge contra `main`. La primera PR hija apunta al tracker; cada hija posterior apunta a su padre inmediato. Solo el tracker integrado, con todos los gates aprobados, llega finalmente a `main`.

## Decisiones y razones

| Decisión | Razón |
|---|---|
| Rust es autoridad nativa | El DOM necesita foco y no puede garantizar captura, reemplazo o teclas globales seguras |
| Spike desechable antes del producto | La viabilidad de foco y portapapeles es existencial y debe probarse antes de invertir |
| Polling 50 ms × 10, without fixed capture sleep | Bounds observation cadence; it does not prove attribution, cancellation, or quiescence |
| Native capture receipt and Copy lifecycle | Bind text to the source app and dispatched operation; complete timeout only after proven quiescence or guarded late drainage |
| Platform write-marker guard for capture and replacement | Prove ordering only; restore on the exact recorded post-write marker and preserve every later write, including identical content |
| Proxy propio con puertos | Mantiene secretos fuera del cliente y evita acoplar dominio a vendors no elegidos |
| Streams autorizados por entitlement; duales en paralelo | Free no solicita `improved`; los requests duales cumplen latencia percibida y conservan una salida útil si la otra falla |
| Resultados aceptables solo al completar | Evita reemplazar con fragmentos o carreras de cancelación |
| Stores locales separados | Reduce alcance de datos y permite políticas distintas para preferencias, sesión e historial |
| Capacidades Tauri por SO | Minimiza privilegios y hace auditable cada diferencia nativa |
| Feature branch chain | El producto debe integrarse completo antes de `main` y superar el presupuesto de revisión por slices |

No se seleccionan proveedores de LLM, identidad, billing, hosting, telemetría, crash reporting, base de datos, instalador o certificados.

## Arquitectura de pruebas y evidencia

| Capa | Qué demuestra | Evidencia |
|---|---|---|
| Rust unit/integration | States, stale events, Copy lifecycle, attribution, marker polling, clipboard guards, and port failures | Deterministic mocked-port races: competing first write, ambiguous attribution, post-final-poll completion, proven cancellation/quiescence, unavailable quiescence, and existing restoration guards |
| TypeScript component | Reducer, estados, overflow, foco visible, reduced motion y accesibilidad | Queries por roles y snapshots enfocados |
| Contract/API | Orden auth→entitlement→quota→cache/provider, Free solo corregido sin provider/evento `improved`, Pro dual paralelo, cancelación y redacción | Suite contra fakes y proxy local |
| Runtime desktop | Atajo→captura→overlay→acción→reemplazo | Harness repetible en macOS y Windows |
| Gate Fase 1 | Cinco apps/SO, clipboard, foco y teclas | Platform-specific attribution and Copy-lifecycle receipts plus write-marker evidence, payload hashes/types, text-free logs, and a 20-second video |
| Release | Instalación, firma, permisos, lifecycle, reinstalación y estados | Receipts en `evidence/release/` y vídeo de 20 s por fase |

Un test verde no sustituye un gate humano de plataforma. Si falta un SO, una aplicación o un camino de error, el gate permanece incompleto.

## Mapa documental

| Necesidad | Documento |
|---|---|
| Por qué y alcance | `openspec/changes/nitido/proposal.md` |
| Requisitos vinculantes | `openspec/changes/nitido/specs/*/spec.md` |
| Decisiones técnicas originales | `openspec/changes/nitido/design.md` |
| Secuencia ejecutable expandida | `TASKS.md` |
| Calidad exigida para cerrar trabajo | `DEFINITION_OF_DONE.md` |
| Señales y mitigaciones | `RISKS.md` |
| Decisiones humanas pendientes y cerradas | `PREGUNTAS_ABIERTAS.md` |
| Evidencia del gate nativo | `tools/native-spike/evidence/` y `evidence/phase-1/` |
| Evidencia de distribución | `evidence/release/` |

# Preguntas abiertas y decisiones cerradas

Este documento evita dos fallos: construir contratos críticos por intuición y volver a preguntar decisiones ya cerradas. Las decisiones de vendor deben conservar ports/adapters y no modifican el gate nativo.

## Decisiones que bloquean Fase 2, 3 o 4

| ID | Deadline | Pregunta que debe resolverse | Salida verificable |
|---|---|---|---|
| Q-B2-01 | Antes de cerrar Fase 2 | ¿Qué forma de identidad y autenticación vincula instalación, sesión y entitlement, y se permite Free anónimo antes de sign-in? | Contrato de sesión, renovación/revocación, identidad de cuota y comportamiento offline; vendor puede seguir abstracto |
| Q-B2-02 | Antes de usar IA real en Fase 2 | ¿Qué proveedores/modelos sirven `corrected` e `improved`, con qué timeout, fallback, coste y límites? | Matriz de evaluación `es-ES`, adapter elegido y presupuesto de coste/latencia; los fakes permiten trabajo previo |
| Q-B2-03 | Antes de implementar cuota real en Fase 2 | ¿Cuándo reinician las 10 correcciones Free: timezone, instante, DST y tratamiento multidispositivo? | Regla autoritativa del proxy y campos de reset mostrables por cliente |
| Q-B2-04 | Antes de habilitar cache o logs productivos en Fase 2 | ¿Qué retención se permite para texto sensible, prompts, outputs, logs y cache; cuál es TTL, base legal y proceso de borrado? | Política de no-retención/redacción, allowlist de logs, TTL y aprobación explícita de cache; por defecto cache deshabilitada |
| Q-B2-05 | Antes de cerrar el estado de texto largo en Fase 2 | ¿Cuál es el tamaño máximo y qué significa procesar por partes respecto a orden, contexto, fallo parcial, cancelación y atomicidad del reemplazo? | Límite medible y contrato completo; hasta entonces no se envía ni reemplaza texto largo |
| Q-B2-06 | Antes de cerrar cancelación en Fase 2 | Tras iniciar uno o ambos streams, ¿qué confirma cancelación, cómo se factura/consume cuota y puede conservarse algún resultado completado? | Diagrama de estados; ningún parcial seleccionable y cancel endpoint idempotente |
| Q-B3-01 | Antes de enviar historial en Fase 3 | ¿Qué retención, máximo, exportación, borrado, protección at rest y acceso tras perder Pro tendrá el historial local? | Política local, controles UI y casos de prueba; nunca historial servidor |
| Q-B3-02 | Antes de enviar tono en Fase 3 | ¿Qué presets de tono soporta Pro y cómo se expresa el objetivo de formalidad sin alterar hechos, voz o intención? | Lista cerrada, copy y fixtures de aceptación `es-ES` |
| Q-B4-01 | Antes de desplegar Fase 4 | ¿Qué hosting/runtime ejecuta el proxy y qué regiones, escalado, secrets, health checks y rollback exige? | Adapter/deployment manifest, runbook y SLO; no se prescribe vendor aquí |
| Q-B4-02 | Antes de vender Pro en Fase 4 | ¿Qué proveedor y flujo de billing sincronizan mensual 7,99 EUR y anual 69 EUR con entitlement, renovación, cancelación y reembolso? | Webhook/idempotencia, estados de suscripción y conciliación; precios no se reabren |
| Q-B4-03 | Antes de firmar macOS en Fase 4 | ¿Está disponible la cuenta Apple Developer, certificados, identidad de firma, credenciales de notarización y owner de renovación? | Inventario seguro y receipt de firma/notarización sin secretos |
| Q-B4-04 | Antes de declarar Windows release | ¿Cuál es la política de firma Windows y qué certificado/timestamp/reputación de SmartScreen se exige? | ADR de firma, owner/renovación y receipt de validación; sin elegir vendor de certificado aquí |

## Decisiones que pueden avanzar en paralelo

| ID | Decisión paralela | No bloquea | Gate máximo |
|---|---|---|---|
| Q-P-01 | Selección comercial de vendors para Q-B2-01, Q-B2-02 y Q-B4-02 | Fase 1 ni contratos con fakes/ports | El deadline de cada Q-B asociado |
| Q-P-02 | Evaluación de runtimes de hosting para Q-B4-01 | Circuito local y tests de contrato | Despliegue de Fase 4 |
| Q-P-03 | ¿Habrá telemetría o crash reporting opt-in, qué consentimiento se pide y qué campos/dumps se excluyen? | Fases 1–2 si permanece deshabilitado | Antes de instrumentar o distribuir Fase 4 |
| Q-P-04 | Adquisición y custodia de cuentas/certificados Apple y Windows | Desarrollo con artefactos no release | Gates 4.2 y 4.3 |
| Q-P-05 | Evaluación de tecnología de installer y base de datos | Contratos y evidencia funcional | Antes de fijar pipeline/store; vendors siguen fuera del OpenSpec |

Toda decisión paralela debe registrar owner, fecha límite, criterios, alternativa de rollback y contrato que afecta. No introducir SDKs de vendor en dominio mientras esté abierta.

## Decisiones cerradas que no deben preguntarse otra vez

| Tema | Decisión vinculante |
|---|---|
| Plataformas y stack | Solo macOS y Windows; Tauri v2, Rust core, React/TypeScript/Tailwind |
| Entrada | Texto seleccionado y atajo global configurable; keyboard-first; tray/menu bar; sin Dock en macOS |
| Autoridad | Rust controla foco, teclado, captura, reemplazo y transiciones; React renderiza |
| Capture | The native port owns a tokenized Copy lifecycle and returns platform-evidenced source/operation attribution; markers prove ordering only; no attributed text means no proxy/replacement |
| Clipboard | Cleanup is mandatory; timeout waits for cancellation/quiescence or guarded attributed late drainage; exact-marker restoration preserves later writes; unavailable attribution, quiescence, or marker authority preserves current state and fails viability; explicit Copy remains authorized |
| Gate | Cinco aplicaciones heterogéneas reales en ambos SO, clipboard y foco preservados; ninguna fase posterior lo salta |
| IA | Proxy propio; Free solicita solo corregido; cuando el entitlement lo permite, corregido/mejorado se transmiten en paralelo; API keys nunca en cliente; salida solo español de España |
| Fidelidad | Corregido conserva vocabulario, estilo, orden, información y registro; mejorado conserva voz/formalidad y no inventa |
| Aceptación | Solo outputs `completed`; stale responses se ignoran; nuevo atajo/Escape cancela todos los streams solicitados |
| Galerada | Colores, fuentes, marcas de margen, motion 180/120 ms, geometría 560 px/70 %, edge correction y reduced motion están cerrados |
| Teclas | `Enter` acepta corregido; `Shift+Enter`, mejorado disponible/autorizado; `Tab` solo cambia foco visual/preview y no redefine `Enter`; handling en Rust |
| Estados | Carga, streaming, no selección, offline, límite, demasiado largo, permiso macOS, cancelado, error, fallo parcial, entitlement y estado local explícitos |
| Free | Exactamente 10 correcciones por día, solo modo corregido y sin caducidad |
| Pro | Ilimitado + mejorado + tono + historial local; 7,99 EUR/mes o 69 EUR/año |
| Historial | Solo local, opt-in y Pro; nunca historial servidor; perder entitlement no borra en silencio |
| Fuera de alcance | Linux, mobile, acceso directo a LLM, claves cliente y selección impuesta de vendors |

# Plan maestro de ejecución

Este plan expande las unidades SDD sin renumerarlas. Se ejecuta con WIP 1, salvo decisiones humanas marcadas que pueden avanzar en paralelo. Cada tarea debe satisfacer `DEFINITION_OF_DONE.md` y dejar la rama ejecutable.

## Contrato de carga de revisión

Decision needed before apply: No
Chained PRs recommended: Yes
Chain strategy: feature-branch-chain
400-line budget risk: High

OpenSpec propone siete work units para 3.000–5.000 líneas. Siete slices no garantizan el máximo de 400 líneas, por lo que este plan conserva esas unidades conceptuales pero las distribuye en 15 PR hijas. Si una slice proyecta más de 400 líneas autorales o 60 minutos de revisión, se divide otra vez antes de abrirla.

## Cadena de entrega

```text
main
 └── feat/nitido                         <- tracker draft/no-merge; única PR final a main
      ↑ PR #01 base: feat/nitido
      └── feat/nitido-01-spike-core
           ↑ PR #02 base: feat/nitido-01-spike-core
           └── feat/nitido-02-spike-proof
                ↑ ... cada PR hija apunta al padre inmediato ...
                └── feat/nitido-15-release-proof
```

PR #1 apunta al tracker. Cada hija posterior apunta a la rama de la hija inmediatamente anterior. Los hijos se revisan e integran en orden; el tracker permanece draft/no-merge y solo él termina apuntando a `main`. Una diff que incluya trabajo de otro hijo es un error de base y debe retarget/rebase antes de revisar.

## Slices y commits

| Slice | Tareas | Resultado revisable | Conventional Commits de unidad |
|---|---|---|---|
| PR-01 | 1.1–1.4 | Spike core con contratos y guards mock | `test(spike): define native safety contracts`; `feat(spike): preserve clipboard transactions` |
| PR-02 | 1.5–1.V | Evidencia real y gate de viabilidad | `feat(spike): prove focus-safe keyboard flow`; `docs(spike): record viability gate evidence` |
| PR-03 | 2.0–2.3 | Monorepo, contratos y fronteras fail-closed | `build(core): scaffold executable workspaces`; `test(proxy): lock security ordering` |
| PR-04 | 2.4–2.6 | Proxy con cuota, streams y cancelación | `feat(proxy): enforce transformation entitlements`; `feat(proxy): stream parallel outputs` |
| PR-05 | 2.7–2.8 | Máquina nativa de producto | `test(desktop): lock workflow generations`; `feat(desktop): own native transformation flow` |
| PR-06 | 2.9–2.V | Circuito React integrado y demostrado | `feat(overlay): render native transformation events`; `test(circuit): prove shortcut to replacement` |
| PR-07 | 3.1–3.2A | Sistema visual y resultados Galerada | `feat(ui): establish galerada result surface` |
| PR-08 | 3.3–3.5A | Carga, no selección, permisos y onboarding | `feat(ui): present capture and permission states` |
| PR-09 | 3.6–3.8 | Offline, límite y texto largo | `feat(ui): present recoverable request boundaries` |
| PR-10 | 3.9–3.12 | Cancelación, errores y entitlement | `feat(ui): isolate terminal stream states` |
| PR-11 | 3.13–3.14A | Atajo, stores protegidos y fallos locales | `feat(settings): persist valid native preferences` |
| PR-12 | 3.15–3.V | Historial, tray/menu bar y evidencia presentable | `feat(history): keep pro history local`; `feat(desktop): complete resident lifecycle` |
| PR-13 | 4.1–4.2 | Decisiones release, proxy desplegable y macOS | `build(release): prepare proxy and notarized macos artifact` |
| PR-14 | 4.3–4.4 | Windows y CI dual | `build(release): sign windows distribution`; `ci(release): require dual-platform receipts` |
| PR-15 | 4.5–4.V | Receipts y demostración final | `docs(release): record distributable evidence` |

Tests, docs y receipts permanecen en el mismo commit de la conducta que verifican. Cada PR documenta inicio, fin, dependencia, follow-up, exclusiones, comando enfocado, runtime harness, rollback y líneas cambiadas.

## Grafo de dependencias

```mermaid
flowchart TD
  A11[1.1] --> A13[1.3] --> A14[1.4]
  A11 --> A14
  A12[1.2] --> A15[1.5]
  A14 --> A15 --> G1[1.6 GATE] --> V1[1.V]
  A12 --> G1
  V1 --> B20[2.0]
  V1 --> B21[2.1 decisión]
  V1 --> B22[2.2 decisión]
  B20 --> B23[2.3] --> B24[2.4]
  B21 --> B24
  B22 --> B24 --> B25[2.5] --> B26[2.6]
  B20 --> B27[2.7] --> B28[2.8]
  B22 --> B28
  B26 --> B28 --> B29[2.9] --> B210[2.10] --> V2[2.V]
  B26 --> B210
  V2 --> C31[3.1 decisión]
  V2 --> C32[3.2]
  C31 --> C32A[3.2A]
  C32 --> C32A
  C32 --> STATES[3.3–3.12]
  V2 --> SETTINGS[3.13–3.16]
  C31 --> C315[3.15]
  C32A --> V3[3.V]
  STATES --> V3
  SETTINGS --> V3
  V3 --> D41[4.1 decisión]
  V3 --> D41A[4.1A]
  D41 --> D42[4.2]
  D41 --> D43[4.3]
  D41A --> D44[4.4]
  D42 --> D44
  D43 --> D44 --> D45[4.5] --> V4[4.V]
```

## Fase 1: Spike de viabilidad

### [1.1] Crea el harness nativo desechable

**Fase:** 1
**Depende de:** ninguna
**Bloquea a:** 1.3, 1.4
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `tools/native-spike/Cargo.toml`, `tools/native-spike/src/`, `tools/native-spike/evidence/schema.json`

**Objetivo**
Disponer de un crate ejecutable con puertos mock y un schema de receipt versionado.

**Criterios de aceptación**
- [ ] `cargo test -p native-spike` pasa con un smoke test y mocks deterministas.
- [ ] The schema requires OS, version, intended source application, path, Copy operation token/lifecycle, attribution evidence/result, post-write/current markers, cancellation/quiescence or late-drain evidence, clipboard payload hashes/types, focus, limitation, and result.

**Cómo se verifica**
Ejecutar la suite del crate y validar un receipt válido y otro incompleto contra el schema.

**Notas / trampas conocidas**
El spike es desechable; solo pueden graduarse contratos probados, no adaptadores experimentales.

### [1.2] [DECISIÓN HUMANA] Aprueba el preflight dual de plataforma

**Fase:** 1
**Depende de:** ninguna
**Bloquea a:** 1.5, 1.6
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `tools/native-spike/evidence/preflight.md`

**Objetivo**
Confirmar en paralelo equipos macOS/Windows y cinco aplicaciones heterogéneas reales por SO.

**Criterios de aceptación**
- [ ] macOS y Windows tienen dispositivo, versión, owner y matriz de cinco apps: nativa, browser, Electron, editor y terminal-like.
- [ ] Se identifica acceso futuro a cuentas/certificados sin convertirlo en requisito del spike.

**Cómo se verifica**
Revisar que la matriz cubre ambos SO, no repite una sola familia de app y tiene fecha de ejecución.

**Notas / trampas conocidas**
No aceptar máquinas virtuales o apps clonadas como sustituto automático de diversidad real.

### [1.3] Fija los contratos RED de seguridad nativa

**Fase:** 1
**Depende de:** 1.1
**Bloquea a:** 1.4
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `tools/native-spike/src/workflow_test.rs`, `tools/native-spike/src/fail_closed.rs`

**Objetivo**
Prove that stale/invalid actions, permission denial, capture attribution races, late Copy completion, unavailable quiescence, paste failure, changed or unavailable clipboard markers, and focus theft fail closed.

**Criterios de aceptación**
- [ ] Se conserva evidencia RED contra un double inseguro para cada camino.
- [ ] La suite normal termina verde contra un stub fail-closed y el crate sigue ejecutable.

**Cómo se verifica**
Ejecutar los tests enfocados, revisar el receipt RED y repetir la suite completa con el stub seguro.

**Notas / trampas conocidas**
No dejar tests fallando en la rama ni convertir el stub en implementación de producto.

### [1.4] Implementa transacciones de clipboard en el spike

**Fase:** 1
**Depende de:** 1.1, 1.3
**Bloquea a:** 1.5
**Esfuerzo:** L  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `tools/native-spike/src/{workflow,clipboard,ports}.rs`

**Objetivo**
Capture through a native port-owned Copy operation that returns a source-attributed receipt; retain exact-marker restoration guards for attributed capture and replacement writes.

**Criterios de aceptación**
- [ ] A platform marker proves ordering only. The capture receipt binds the observed write to the intended source application and dispatched Copy operation using platform evidence; unattributed text never reaches proxy/replacement.
- [ ] Polling remains approximately 50 ms for at most 10 attempts, but expiry completes only after cancellation plus quiescence or safe drainage of an attributed late completion under marker guards.
- [ ] Deterministic tests cover a competing write before the first observed change, ambiguous attribution, Copy completing just after the final poll, cancellation/quiescence success, and unavailable quiescence failing the gate with no proxy/replacement.
- [ ] Existing tests still prove exact-marker restoration, preservation of changed-marker different/identical content, and fail-closed marker limitations; content evidence never authorizes attribution or restoration.

**Cómo se verifica**
Run tests with a fake clock, controllable Copy lifecycle, proxy/replacement spies, and marker-aware race injection; validate attribution/quiescence receipts and multi-format preservation.

**Notas / trampas conocidas**
El intervalo acotado posterior al paste no debe reutilizarse como espera fija de captura.

### [1.5] Prueba overlay y teclado nativos sin foco

**Fase:** 1
**Depende de:** 1.2, 1.4
**Bloquea a:** 1.6
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `tools/native-spike/src/platform/{macos,windows}/`, `tools/native-spike/src/overlay.rs`

**Objetivo**
Demostrar que una ventana nativa visible recibe acciones en Rust sin activar el overlay.

**Criterios de aceptación**
- [ ] macOS usa ventana precreada no focusable/always-on-top y conserva activa la app origen.
- [ ] Windows conserva foco como usuario estándar; Enter, Shift+Enter, copy, Escape y Tab llegan a Rust en ambos SO.

**Cómo se verifica**
Ejecutar el harness en macOS y Windows, registrar active-window antes/después y accionar todas las teclas.

**Notas / trampas conocidas**
`setFocusable(false)` por sí solo no prueba que macOS no active la ventana.

### [1.6] Evalúa el gate duro de viabilidad

**Fase:** 1
**Depende de:** 1.2, 1.5
**Bloquea a:** 1.V
**Esfuerzo:** L  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `tools/native-spike/evidence/`, `evidence/phase-1/gate.json`

**Objetivo**
Emitir un gate all-pass solo si la matriz completa demuestra los invariantes en ambos SO.

**Criterios de aceptación**
- [ ] Five heterogeneous apps on macOS and five on Windows prove source/operation-attributed capture, replacement, clipboard preservation, Copy quiescence or safe late drainage, focus, and keys.
- [ ] Any missing receipt, capture ambiguity, success/error/timeout/cancellation failure, or unavailable attribution, quiescence, or marker evidence produces gate `failed` and blocks Phases 2–4.

**Cómo se verifica**
Validate receipts against the schema, run the evaluator, and manually review platform attribution, operation lifecycle, quiescence/late drainage, markers, payload hashes/types, limitations, and focus by app/OS.

**Notas / trampas conocidas**
No promediar resultados: un solo fallo impide pasar. Los logs y vídeos no deben contener texto sensible.

### [1.V] Graba la demostración de 20 segundos del spike

**Fase:** 1
**Depende de:** 1.6
**Bloquea a:** 2.0, 2.1, 2.2
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `evidence/phase-1/demo-20s.md`, artefactos de vídeo referenciados

**Objetivo**
Dejar una demostración de 20 segundos que haga auditable el resultado del gate.

**Criterios de aceptación**
- [ ] El vídeo muestra atajo, overlay sin foco, acción nativa, reemplazo y clipboard preservado.
- [ ] La ficha enlaza receipts de macOS y Windows y contiene duración/hash sin texto sensible.

**Cómo se verifica**
Reproducir el vídeo de principio a fin y seguir sus enlaces a evidencia all-pass de ambos SO.

**Notas / trampas conocidas**
El vídeo resume; no reemplaza la matriz ni autoriza pasar si `1.6` falla.

## Fase 2: Circuito completo

### [2.0] Inicializa el monorepo ejecutable

**Fase:** 2
**Depende de:** 1.V
**Bloquea a:** 2.3, 2.7, 2.9
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** workspace raíz, `apps/desktop/`, `services/proxy/`, `contracts/`

**Objetivo**
Crear el scaffold mínimo Tauri v2, React/TypeScript/Tailwind y proxy sin imponer vendors.

**Criterios de aceptación**
- [ ] Install, lint, typecheck, tests y builds mínimos se ejecutan con versiones fijadas y lockfiles.
- [ ] Desktop y proxy arrancan con fakes; no existe SDK ni credencial de LLM/auth/billing/hosting.

**Cómo se verifica**
Ejecutar los scripts raíz documentados y abrir la shell desktop junto al health fake del proxy.

**Notas / trampas conocidas**
No copiar adaptadores del spike; graduar únicamente interfaces justificadas por evidencia.

### [2.1] [DECISIÓN HUMANA] Registra adapters de vendors

**Fase:** 2
**Depende de:** 1.V
**Bloquea a:** 2.4, 4.1A
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `contracts/decisions.md`

**Objetivo**
Registrar LLM, identidad, billing y hosting aprobados o confirmar adapters fake hasta sus gates.

**Criterios de aceptación**
- [ ] Cada categoría indica decisión, owner, deadline, criterios y fallback abstracto.
- [ ] Ninguna ausencia bloquea Fase 1 ni introduce vendor en contratos de dominio.

**Cómo se verifica**
Revisar la tabla contra `PREGUNTAS_ABIERTAS.md` y comprobar que toda opción tiene port/fake.

**Notas / trampas conocidas**
Elegir un vendor no resuelve automáticamente privacidad, reset, cancelación o entitlement.

### [2.2] [DECISIÓN HUMANA] Cierra políticas del circuito

**Fase:** 2
**Depende de:** 1.V
**Bloquea a:** 2.4, 2.6, 2.8
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `contracts/decisions.md`, `PREGUNTAS_ABIERTAS.md`

**Objetivo**
Aprobar identidad/reset, máximo de input, privacidad/cache y cancelación/reemplazo antes de cerrar Fase 2.

**Criterios de aceptación**
- [ ] Q-B2-01, Q-B2-03, Q-B2-04, Q-B2-05 y Q-B2-06 tienen decisión y tests derivados.
- [ ] Texto largo queda rechazado sin envío hasta existir política completa de chunking atómico.

**Cómo se verifica**
Revisar ADRs y trazar cada decisión a contrato, riesgo y criterio de aceptación.

**Notas / trampas conocidas**
Esta tarea puede correr en paralelo al scaffold, pero bloquea las implementaciones indicadas.

### [2.3] Fija contratos RED de seguridad del proxy

**Fase:** 2
**Depende de:** 2.0
**Bloquea a:** 2.4
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `services/proxy/tests/security.test.ts`, `services/proxy/src/fail-closed.ts`

**Objetivo**
Bloquear acceso inválido antes de cache/proveedor y prohibir secretos o historial servidor.

**Criterios de aceptación**
- [ ] La evidencia RED demuestra que un double inseguro viola orden, redacción y no-retención.
- [ ] El stub fail-closed deja la suite normal verde y el proxy local ejecutable.

**Cómo se verifica**
Ejecutar tests con spies de cache/proveedor y un canary sensible que nunca aparezca en logs.

**Notas / trampas conocidas**
No confundir autenticación con autorización de modo, tono o historial.

### [2.4] Implementa autoridad de sesión, entitlement y cuota

**Fase:** 2
**Depende de:** 2.1, 2.2, 2.3
**Bloquea a:** 2.5, 2.6
**Esfuerzo:** L  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `contracts/`, `services/proxy/{domain,ports,adapters}/`

**Objetivo**
Hacer autoritativo al proxy para acceso, Free/Pro, validación, cuota y cache aprobada.

**Criterios de aceptación**
- [ ] Free permite exactamente la décima corregida, rechaza la undécima y no ofrece mejorado/tono/historial; Pro es ilimitado.
- [ ] Auth→entitlement→quota ocurre antes de cache/proveedor; keys HMAC y TTL solo se activan si Q-B2-04 lo permite.

**Cómo se verifica**
Ejecutar tests de contrato secuenciales y concurrentes, inspeccionar spies y reiniciar el proxy sin perder autoridad esperada.

**Notas / trampas conocidas**
Los cache hits también consumen/aplican cuota; el cliente nunca calcula el reset.

### [2.5] Fija contratos RED de streaming concurrente

**Fase:** 2
**Depende de:** 2.4
**Bloquea a:** 2.6
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `services/proxy/tests/streaming.test.ts`

**Objetivo**
Especificar outputs condicionados por entitlement, paralelo dual, fallo parcial, completado, cancelación y fidelidad `es-ES` sin romper ejecución.

**Criterios de aceptación**
- [ ] La evidencia RED falla si Free contacta o emite `improved`, o si un request dual usa providers seriales, habilita parciales o cancela de forma no idempotente.
- [ ] El double seguro mantiene suite verde y emite eventos independientes con `requestId/generation/outputKind`.

**Cómo se verifica**
Controlar reloj y barreras de ambos providers; afirmar solapamiento y orden por stream.

**Notas / trampas conocidas**
No imponer orden global entre chunks de streams distintos.

### [2.6] Implementa streams, cancelación y eventos terminales

**Fase:** 2
**Depende de:** 2.2, 2.4, 2.5
**Bloquea a:** 2.8, 2.10
**Esfuerzo:** L  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `services/proxy/`, `contracts/transformation-events.*`

**Objetivo**
Transmitir solo los outputs autorizados, con paralelo dual, cancelación idempotente y errores estables.

**Criterios de aceptación**
- [ ] Free solicita/emite solo corregido; Pro solicita corregido y mejorado en paralelo, ambos cumplen prompts `es-ES`, y un fallo deja usable al hermano completado.
- [ ] Offline, limit, too-long, cancelled y transformation-error son códigos distintos; too-long no contacta provider.

**Cómo se verifica**
Ejecutar proxy con providers fake lentos/fallidos y consumir stream/cancel desde el harness de contrato.

**Notas / trampas conocidas**
No loguear chunks ni conservar historial servidor; medir solo metadatos seguros.

### [2.7] Fija contratos RED de generaciones nativas

**Fase:** 2
**Depende de:** 2.0
**Bloquea a:** 2.8
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src-tauri/src/workflow/tests.rs`, `apps/desktop/src-tauri/src/workflow/fail_closed.rs`

**Objetivo**
Especificar stale generation, abort por Escape/nuevo atajo y selección solo tras completado.

**Criterios de aceptación**
- [ ] Evidencia RED demuestra reemplazo stale y parcial contra un reducer inseguro.
- [ ] Stub fail-closed mantiene `cargo test -p desktop` verde y el desktop arranca.

**Cómo se verifica**
Inyectar eventos fuera de orden y acciones inválidas; afirmar que no se llama a `ReplacePort`.

**Notas / trampas conocidas**
La UI también filtra stale para presentación, pero Rust sigue siendo la barrera autoritativa.

### [2.8] Implementa el workflow Rust de producto

**Fase:** 2
**Depende de:** 2.2, 2.6, 2.7
**Bloquea a:** 2.9
**Esfuerzo:** L  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src-tauri/src/{workflow,ports,platform}/`, `apps/desktop/src-tauri/capabilities/`

**Objetivo**
Integrar captura, proxy, eventos, acciones y reemplazo bajo una máquina Rust allowlisted.

**Criterios de aceptación**
- [ ] macOS checks Accessibility and retains focus; Windows works without elevation; both restore only on the exact recorded post-write marker and preserve later writes, including identical content.
- [ ] Capacidades son específicas por SO y nuevo atajo/Escape aborta todos los streams solicitados sin reemplazo stale.

**Cómo se verifica**
Ejecutar unit/integration y harness atajo→replace en macOS y Windows con proxy fake.

**Notas / trampas conocidas**
No ampliar ACL para resolver errores de integración; justificar cada capability.

### [2.9] Conecta la shell React a eventos e intents nativos

**Fase:** 2
**Depende de:** 2.0, 2.8
**Bloquea a:** 2.10
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/{overlay,contracts}/`

**Objetivo**
Renderizar el estado tipado activo y enviar intents sin trasladar autoridad al frontend.

**Criterios de aceptación**
- [ ] Reducer ignora stale events y nunca habilita chunks no completados.
- [ ] La shell arranca, muestra solo streams autorizados (uno para Free, dos independientes para Pro) y todas las acciones se validan en Rust.

**Cómo se verifica**
Ejecutar tests de reducer/component y reproducir eventos fixture desde desktop con proxy fake.

**Notas / trampas conocidas**
No usar listeners DOM como fuente de verdad para teclas críticas.

### [2.10] Demuestra el circuito extremo a extremo

**Fase:** 2
**Depende de:** 2.6, 2.9
**Bloquea a:** 2.V
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `tests/contract/`, `tests/platform/circuit/`, `evidence/phase-2/`

**Objetivo**
Probar atajo→captura→streams por entitlement→selección→reemplazo con cancelación y fallo parcial dual.

**Criterios de aceptación**
- [ ] macOS y Windows completan el happy path y preservan foco/clipboard con proxy fake reproducible.
- [ ] Free no genera request/evento `improved`; en Pro, cancel, stale y fallo de un stream no corrompen texto ni impiden usar el output hermano completado.

**Cómo se verifica**
Ejecutar suite de contratos y harness dual; guardar receipt sin contenido sensible.

**Notas / trampas conocidas**
Los fakes validan arquitectura, no calidad del modelo real.

### [2.V] Graba la demostración de 20 segundos del circuito

**Fase:** 2
**Depende de:** 2.10
**Bloquea a:** 3.1, 3.2, 3.13, 3.14, 3.16
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `evidence/phase-2/demo-20s.md`, artefactos de vídeo referenciados

**Objetivo**
Mostrar en 20 segundos ambos streams de un request Pro autorizado y un reemplazo seguro desde una aplicación real.

**Criterios de aceptación**
- [ ] La demostración hace visible el paralelo, la selección completada y el reemplazo.
- [ ] Ficha y hash enlazan receipts macOS/Windows y no muestran texto sensible real.

**Cómo se verifica**
Reproducir el vídeo y contrastar cada corte con el receipt de `2.10`.

**Notas / trampas conocidas**
No acelerar el vídeo hasta ocultar latencia o estados de carga.

## Fase 3: Producto presentable

### [3.1] [DECISIÓN HUMANA] Cierra tonos e historial local

**Fase:** 3
**Depende de:** 2.V
**Bloquea a:** 3.2A, 3.15
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `contracts/decisions.md`, `PREGUNTAS_ABIERTAS.md`

**Objetivo**
Aprobar presets de tono y lifecycle/protección del historial sin reabrir entitlement ni precios.

**Criterios de aceptación**
- [ ] Q-B3-01 y Q-B3-02 tienen owner, política, fixtures y comportamiento de pérdida de Pro.
- [ ] La decisión mantiene historial local opt-in y prohíbe sincronización o borrado silencioso.

**Cómo se verifica**
Trazar decisiones a tests de UI/store y revisar que Free/Pro siguen los contratos cerrados.

**Notas / trampas conocidas**
Puede avanzar en paralelo al sistema visual, pero bloquea resultados con tono e historial.

### [3.2] Establece tokens y geometría Galerada

**Fase:** 3
**Depende de:** 2.V
**Bloquea a:** 3.2A, 3.3, 3.4, 3.5, 3.6, 3.7, 3.8, 3.9, 3.10, 3.11, 3.12
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/styles/theme.css`, `apps/desktop/src/overlay/layout/`

**Objetivo**
Codificar colores, fuentes, 560 px/70 %, edge correction, overflow y motion cerrados.

**Criterios de aceptación**
- [ ] Tokens coinciden exactamente con Galerada y las fuentes se cargan sin fallback silencioso.
- [ ] Overlay permanece en área útil y `prefers-reduced-motion` reduce 180/120 ms y streaming visual.

**Cómo se verifica**
Ejecutar tests de layout en tamaños/bordes y comparar fixtures visuales normal/reduced motion.

**Notas / trampas conocidas**
La altura es tope de contenido, no permiso para salir de la pantalla.

### [3.2A] Presenta resultados y marcas de corrección

**Fase:** 3
**Depende de:** 3.1, 3.2
**Bloquea a:** 3.V
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/results/`

**Objetivo**
Mostrar outputs completados, alternancia, tonos aprobados y explicación de cambios con estética cerrada.

**Criterios de aceptación**
- [ ] Marcas discretas aparecen en margen izquierdo y hover/foco explica palabra cambiada sin subrayado rojo.
- [ ] Tab cambia solo foco visual/preview; Enter acepta siempre corregido, Shift+Enter acepta mejorado disponible/autorizado y copy no reemplaza, con Rust como owner.

**Cómo se verifica**
Ejecutar tests accesibles y harness de teclado; inspeccionar ambos modos y reduced motion.

**Notas / trampas conocidas**
No inventar explicación si el contrato de proveedor no entrega evidencia fiable.

### [3.3] Implementa el estado de carga y streaming

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/LoadingState.tsx`

**Objetivo**
Mostrar skeleton y líneas de streaming hasta que exista output útil o estado terminal.

**Criterios de aceptación**
- [ ] Loading se anuncia por rol accesible y no habilita aceptación prematura.
- [ ] Cada stream progresa por separado y respeta reduced motion.

**Cómo se verifica**
Reproducir fixtures lento/parcial y consultar roles, botones y animación.

**Notas / trampas conocidas**
No ocultar un stream aún cargando cuando el hermano termina.

### [3.4] Implementa el estado sin selección

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/NoSelectionState.tsx`

**Objetivo**
Show `Selecciona un texto y vuelve a pulsar ⌥⌘C` only after the Copy operation ends with proven cancellation and quiescence and no attributed capture.

**Criterios de aceptación**
- [ ] After at most 10 polls, the message waits for proven cancellation/quiescence; no request or replacement occurs.
- [ ] Clipboard y foco permanecen idénticos; Escape cierra de forma segura.

**Cómo se verifica**
Run the no-selection fixture and verify the operation receipt, quiescence proof, proxy/replacement spies, clipboard payload hash/types, marker, and focus.

**Notas / trampas conocidas**
El glyph del atajo debe reflejar configuración/plataforma cuando se generalice el copy.

### [3.5] Implementa el estado de permisos

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.5A, 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/PermissionState.tsx`

**Objetivo**
Guiar el permiso Accessibility ausente sin intentar captura.

**Criterios de aceptación**
- [ ] macOS muestra guía en español y recheck; denegar no modifica texto/clipboard.
- [ ] Windows no muestra solicitud de elevación y el flujo estándar sigue disponible.

**Cómo se verifica**
Revocar/denegar en macOS y ejecutar como usuario estándar en Windows; inspeccionar ausencia de capture call.

**Notas / trampas conocidas**
La ruta de ajustes puede variar por versión macOS; documentar versiones soportadas.

### [3.5A] Implementa onboarding de plataforma

**Fase:** 3
**Depende de:** 3.5
**Bloquea a:** 3.V
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/onboarding/`, `apps/desktop/src-tauri/src/platform/`

**Objetivo**
Preparar atajo y permisos sin capturar texto durante onboarding.

**Criterios de aceptación**
- [ ] macOS explica Accessibility y menu bar; Windows explica tray y confirma operación sin elevación.
- [ ] En ambos SO se puede completar con teclado y reabrir desde settings.

**Cómo se verifica**
Ejecutar first-run limpio en macOS/Windows y completar/reabrir onboarding sin selección activa.

**Notas / trampas conocidas**
No bloquear permanentemente el producto si el usuario pospone permiso.

### [3.6] Implementa el estado sin conexión

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/OfflineState.tsx`

**Objetivo**
Mostrar `Sin conexión. Nítido necesita internet para corregir.` preservando la selección.

**Criterios de aceptación**
- [ ] Offline es distinguible de error servidor y ofrece salida/retry explícitos.
- [ ] Retry no reemplaza ni pierde clipboard/foco antes de un completado aceptado.

**Cómo se verifica**
Cortar red en fixture, activar retry y comparar selección/clipboard antes y después.

**Notas / trampas conocidas**
No prometer modo offline: la IA remota es obligatoria.

### [3.7] Implementa el estado de límite Free

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/LimitState.tsx`

**Objetivo**
Mostrar `Has usado tus 10 correcciones de hoy` tras agotar la cuota autoritativa.

**Criterios de aceptación**
- [ ] La décima entrega output y deja cero; la undécima no contacta provider y muestra upgrade/reset disponible.
- [ ] El cliente no calcula ni adelanta reset y no presenta improved/tone a Free.

**Cómo se verifica**
Ejecutar fixture de nueve, diez y once requests e inspeccionar contador y provider spy.

**Notas / trampas conocidas**
No cambiar 10, caducidad o precios desde copy/config accidental.

### [3.8] Implementa el estado de texto demasiado largo

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/TooLongState.tsx`

**Objetivo**
Avisar en español y no enviar input que supera el máximo aprobado.

**Criterios de aceptación**
- [ ] El estado muestra límite y opción de procesar por partes solo si Q-B2-05 define su contrato.
- [ ] Sin política de chunking, no hay request, parcial ni reemplazo.

**Cómo se verifica**
Probar límite-1, límite y límite+1; inspeccionar proxy spy y acciones visibles.

**Notas / trampas conocidas**
No implementar chunking implícito desde frontend.

### [3.9] Implementa el estado cancelado

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/CancelledState.tsx`

**Objetivo**
Cerrar o confirmar cancelación sin dejar resultados parciales accionables.

**Criterios de aceptación**
- [ ] Escape/nuevo atajo cancelan todos los streams solicitados y deshabilitan generaciones anteriores.
- [ ] No se reemplaza ni persiste historial; clipboard y foco se preservan.

**Cómo se verifica**
Cancelar antes/durante/después de un stream y observar intents, store y ReplacePort.

**Notas / trampas conocidas**
Un completado simultáneo no puede ganar después de incrementar generation.

### [3.10] Implementa el estado de error de transformación

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/ErrorState.tsx`

**Objetivo**
Presentar error recuperable sin detalles internos ni corrupción del texto origen.

**Criterios de aceptación**
- [ ] Mensaje genérico en español ofrece retry/cierre y no muestra stack/provider.
- [ ] Retry crea nueva generation; la anterior no puede reemplazar.

**Cómo se verifica**
Inyectar 500/502/503 y respuestas tardías; consultar copy y llamadas de replace.

**Notas / trampas conocidas**
Offline, limit y too-long no deben colapsar en este estado genérico.

### [3.11] Implementa el fallo parcial de stream

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/StreamFailureState.tsx`

**Objetivo**
Mostrar fallo por output conservando usable al hermano completado.

**Criterios de aceptación**
- [ ] El panel fallido tiene estado propio y el completado mantiene copy/accept permitido por entitlement.
- [ ] Un hermano aún parcial no se vuelve aceptable por el fallo.

**Cómo se verifica**
Fallar corregido y luego mejorado en fixtures simétricos; inspeccionar acciones por panel.

**Notas / trampas conocidas**
Shift+Enter no debe aceptar improved fallido o incompleto.

### [3.12] Implementa el entitlement indeterminado

**Fase:** 3
**Depende de:** 3.2
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/overlay/EntitlementState.tsx`

**Objetivo**
Fallar cerrado cuando Pro no puede verificarse y preservar contenido local.

**Criterios de aceptación**
- [ ] Indeterminado no concede improved/tono/historial y ofrece recuperación explícita.
- [ ] Ningún cambio de entitlement borra historial local existente.

**Cómo se verifica**
Interrumpir refresh de sesión/entitlement y comprobar capabilities y store local.

**Notas / trampas conocidas**
No confundir cache de sesión protegida con autorización vigente.

### [3.13] Implementa el cambio válido de atajo

**Fase:** 3
**Depende de:** 2.V
**Bloquea a:** 3.13A, 3.V
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/settings/ShortcutSettings.tsx`, `apps/desktop/src-tauri/src/shortcut/`

**Objetivo**
Cambiar el atajo global sin reinstalar y retirar el anterior de forma atómica.

**Criterios de aceptación**
- [ ] macOS y Windows registran el nuevo atajo y dejan de responder al anterior sin reinicio.
- [ ] Settings es keyboard-accessible y confirma solo después del swap nativo exitoso.

**Cómo se verifica**
Cambiar atajo en ambos SO, probar viejo/nuevo y reiniciar para confirmar persistencia.

**Notas / trampas conocidas**
Registrar primero y desregistrar después puede dejar dos atajos si no hay rollback.

### [3.13A] Implementa el estado de conflicto de atajo

**Fase:** 3
**Depende de:** 3.13
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/settings/ShortcutConflictState.tsx`

**Objetivo**
Rechazar un atajo inválido/ocupado manteniendo activo el último válido.

**Criterios de aceptación**
- [ ] macOS y Windows muestran conflicto explícito sin perder el atajo anterior.
- [ ] El estado no se anuncia como guardado y permite corregir con teclado.

**Cómo se verifica**
Intentar combinaciones inválidas y ocupadas en ambos SO y volver a invocar con el atajo previo.

**Notas / trampas conocidas**
La disponibilidad puede cambiar entre validación y registro; el swap debe ser transaccional.

### [3.14] Protege preferencias y material de sesión

**Fase:** 3
**Depende de:** 2.V
**Bloquea a:** 3.14A, 3.15, 3.V
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src-tauri/src/storage/`, stores de preferencias y sesión

**Objetivo**
Separar preferencias de material sensible y persistir ambos con protección apropiada.

**Criterios de aceptación**
- [ ] Sesión/entitlement usa almacén protegido del SO; preferencias contienen cero texto seleccionado.
- [ ] Escrituras son atómicas y reinicio recupera último estado confirmado.

**Cómo se verifica**
Inspeccionar stores, reiniciar, inyectar corte de escritura y escanear canary de texto.

**Notas / trampas conocidas**
No usar `localStorage` para tokens ni mezclar historial con preferencias.

### [3.14A] Implementa el error de estado local

**Fase:** 3
**Depende de:** 3.14
**Bloquea a:** 3.V
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/settings/LocalStateError.tsx`

**Objetivo**
Mostrar fallo recuperable de lectura/escritura sin reportar guardado falso.

**Criterios de aceptación**
- [ ] Fallo de read/write tiene estado propio, retry y copy no sensible.
- [ ] Valor previo permanece efectivo y la UI no marca el nuevo como guardado.

**Cómo se verifica**
Inyectar permisos/IO fallidos y consultar estado visual, valor nativo y persistencia tras reinicio.

**Notas / trampas conocidas**
No borrar stores automáticamente como estrategia de recuperación.

### [3.15] Implementa historial Pro exclusivamente local

**Fase:** 3
**Depende de:** 3.1, 3.14
**Bloquea a:** 3.V
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src/history/`, store local de historial

**Objetivo**
Guardar solo transformaciones aceptadas por Pro opt-in bajo la política aprobada.

**Criterios de aceptación**
- [ ] Disabled, Free, cancelado, fallido o solo completado sin aceptar no persisten fuente/output.
- [ ] No existe sync/historial servidor; perder Pro no borra entradas y retención/export/delete siguen Q-B3-01.

**Cómo se verifica**
Ejecutar matriz de entitlement/opt-in/resultado, reiniciar y vigilar tráfico del proxy.

**Notas / trampas conocidas**
El acceso tras perder Pro depende de política, pero el no borrado ya es vinculante.

### [3.16] Completa tray, menu bar y lifecycle residente

**Fase:** 3
**Depende de:** 2.V
**Bloquea a:** 3.V
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `apps/desktop/src-tauri/src/tray/`, configuración Tauri

**Objetivo**
Mantener Nítido residente al cerrar overlay y liberar recursos al salir explícitamente.

**Criterios de aceptación**
- [ ] macOS funciona en menu bar sin Dock; Windows en tray; settings abre sin capturar en ambos.
- [ ] Quit explícito termina proceso y desregistra atajo en macOS y Windows.

**Cómo se verifica**
Cerrar overlay, abrir settings y salir desde control nativo en ambos SO; probar atajo después de quit.

**Notas / trampas conocidas**
Close y quit son acciones distintas; no ocultar procesos huérfanos.

### [3.V] Graba la demostración de 20 segundos del producto

**Fase:** 3
**Depende de:** 3.2A, 3.3, 3.4, 3.5A, 3.6, 3.7, 3.8, 3.9, 3.10, 3.11, 3.12, 3.13A, 3.14A, 3.15, 3.16
**Bloquea a:** 4.1, 4.1A
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `evidence/phase-3/demo-20s.md`, artefactos de vídeo referenciados

**Objetivo**
Mostrar en 20 segundos el producto Galerada keyboard-first y un estado recuperable.

**Criterios de aceptación**
- [ ] Se ven overlay, dos modos, marcas, teclado, tray/menu bar y al menos un error explícito.
- [ ] La ficha enlaza matriz de estados y receipts macOS/Windows sin contenido sensible.

**Cómo se verifica**
Reproducir el vídeo y seguir los enlaces de cada conducta mostrada.

**Notas / trampas conocidas**
No seleccionar solo el SO visualmente más favorable; la evidencia adjunta debe cubrir ambos.

## Fase 4: Distribuible

### [4.1] [DECISIÓN HUMANA] Aprueba credenciales y política de firma

**Fase:** 4
**Depende de:** 3.V
**Bloquea a:** 4.2, 4.3
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `evidence/release/decisions.md`

**Objetivo**
Cerrar cuenta/certificados/notarización macOS y política/certificado Windows sin guardar secretos.

**Criterios de aceptación**
- [ ] macOS registra owner, expiración y acceso seguro de firma/notarización.
- [ ] Windows registra si firma es obligatoria, certificado/timestamp y criterio SmartScreen; sin decisión no hay release.

**Cómo se verifica**
Revisar Q-B4-03/Q-B4-04, inventario redactado y prueba de acceso en ambos pipelines.

**Notas / trampas conocidas**
Puede avanzar en paralelo desde fases previas, pero no se declara completo sin decisión humana.

### [4.1A] Prepara despliegue reversible del proxy

**Fase:** 4
**Depende de:** 2.1, 3.V
**Bloquea a:** 4.4, 4.5
**Esfuerzo:** L  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `services/proxy/`, manifiestos de despliegue, `evidence/release/proxy/`

**Objetivo**
Desplegar el proxy en el runtime aprobado con configuración validada y rollback probado.

**Criterios de aceptación**
- [ ] Startup falla sin secrets/config requeridos; TLS, health/readiness, rate limit y logs redactados están activos.
- [ ] Rollback al artefacto previo se ensaya sin migración destructiva ni historial servidor.

**Cómo se verifica**
Ejecutar smoke/contract contra entorno release, provocar readiness failure y realizar rollback documentado.

**Notas / trampas conocidas**
No seleccionar hosting en esta tarea; consume Q-B4-01 ya aprobada.

### [4.2] Construye y valida el release macOS

**Fase:** 4
**Depende de:** 4.1
**Bloquea a:** 4.4, 4.5
**Esfuerzo:** L  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `.github/workflows/release.yml`, configuración/bundle macOS, `evidence/release/macos/`

**Objetivo**
Producir artefacto macOS firmado/notarizado con lifecycle y permisos correctos.

**Criterios de aceptación**
- [ ] macOS clean-install pasa firma/notarización, menu bar sin Dock, atajo, captura y reemplazo.
- [ ] Permiso denegado muestra guía sin tocar texto/clipboard; Windows no cambia en esta slice, mantiene build/tests verdes y no se declara listo hasta `4.3`.

**Cómo se verifica**
Instalar en dispositivo limpio, ejecutar validadores Apple y receipts de permiso concedido/denegado.

**Notas / trampas conocidas**
Un build CI verde sin notarización aceptada no es artefacto release.

### [4.3] Construye y valida el release Windows

**Fase:** 4
**Depende de:** 4.1
**Bloquea a:** 4.4, 4.5
**Esfuerzo:** L  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** pipeline/installer Windows, `evidence/release/windows/`

**Objetivo**
Producir instalador Windows conforme a la política de firma y usable sin elevación normal.

**Criterios de aceptación**
- [ ] Windows estándar instala, ejecuta tray, atajo, captura y reemplazo sin elevar runtime.
- [ ] Firma/timestamp/SmartScreen cumplen 4.1; macOS no cambia en esta slice, conserva validación de `4.2` y el gate final exige ambos SO.

**Cómo se verifica**
Instalar como usuario estándar, validar firma y recorrer lifecycle completo incluido quit.

**Notas / trampas conocidas**
Apps origen elevadas pueden ser un límite distinto; documentarlo sin elevar Nítido por defecto.

### [4.4] Impone CI dual y alcance de distribución

**Fase:** 4
**Depende de:** 4.1A, 4.2, 4.3
**Bloquea a:** 4.5
**Esfuerzo:** M  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `.github/workflows/ci.yml`, validadores de receipts

**Objetivo**
Rechazar releases sin evidencia macOS+Windows o con targets Linux/mobile.

**Criterios de aceptación**
- [ ] CI falla al retirar un receipt de cualquier SO, alterar schema o omitir firma exigida.
- [ ] Matriz solo contiene macOS y Windows y mantiene tests/contracts/builds ejecutables en ambos.

**Cómo se verifica**
Ejecutar casos negativos controlados y luego pipeline completo verde con receipts restaurados.

**Notas / trampas conocidas**
No contar jobs skipped como evidencia aprobada.

### [4.5] Registra evidencia completa de release

**Fase:** 4
**Depende de:** 4.4
**Bloquea a:** 4.V
**Esfuerzo:** L  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `evidence/release/{macos,windows,manifest}.json`

**Objetivo**
Probar instalación/reinstalación, launch, quit, cleanup, foco, clipboard y estados obligatorios en ambos SO.

**Criterios de aceptación**
- [ ] macOS y Windows tienen receipts all-pass para lifecycle, shortcut, clipboard/foco y rollback/update o reinstalación.
- [ ] Loading, no-selection, offline, limit, too-long y permission-missing donde aplica se ejercitan sin corrupción.

**Cómo se verifica**
Validar manifiesto/hashes, repetir muestra manual en ambos SO y confirmar que CI consume esos receipts.

**Notas / trampas conocidas**
No reutilizar receipts del spike como sustituto de artefactos instalados de release.

### [4.V] Graba la demostración final de 20 segundos

**Fase:** 4
**Depende de:** 4.5
**Bloquea a:** ninguna
**Esfuerzo:** S  (S ≤ 2h · M ≤ 6h · L ≤ 1 día)
**Superficie:** `evidence/release/demo-20s.md`, artefactos de vídeo referenciados

**Objetivo**
Demostrar en 20 segundos que los artefactos distribuidos ejecutan el flujo seguro.

**Criterios de aceptación**
- [ ] El montaje identifica builds macOS/Windows, instalación, atajo, overlay, reemplazo y quit.
- [ ] Hashes enlazan artefactos/receipts aprobados y no exponen texto, cuenta ni certificado sensible.

**Cómo se verifica**
Reproducir el vídeo, resolver hashes y confirmar que `4.5` y CI están all-pass.

**Notas / trampas conocidas**
No declarar release por calidad del vídeo; los gates técnicos y humanos siguen siendo autoritativos.

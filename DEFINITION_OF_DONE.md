# Definición de terminado

Una tarea no está terminada porque compile o se vea bien. Está terminada cuando conserva un repositorio ejecutable, demuestra su contrato con evidencia enfocada y puede revertirse sin retirar trabajo ajeno.

## DoD transversal para cada tarea

- [ ] **Estado ejecutable:** la rama instala, compila y ejecuta el alcance disponible; un fake documentado mantiene el circuito cuando una decisión humana sigue pendiente.
- [ ] **Pruebas:** tests unitarios, de componente, integración o contrato relevantes viajan en la misma unidad; se registra comando enfocado y resultado exacto.
- [ ] **Errores y carga:** todo camino nuevo define loading, éxito, vacío, error, timeout y cancelación aplicables; ningún fallo queda silencioso.
- [ ] **Accesibilidad de teclado:** la función se completa sin ratón; settings conserva foco visible y el overlay usa acciones nativas sin robar foco.
- [ ] **Comportamiento por SO:** cuando toca superficie nativa, existe aceptación explícita y evidencia en macOS y Windows; `N/A` requiere razón normativa, no falta de dispositivo.
- [ ] **Seguridad y privacidad:** inputs validados, privilegio mínimo, secretos fuera del cliente, autorización antes de datos/proveedor y ausencia de texto sensible persistido o logueado.
- [ ] **Observabilidad segura:** solo IDs opacos, estado, duración, tamaños y códigos; nunca fuente, prompt completo, output, sesión o secreto.
- [ ] **Documentación:** contrato, riesgo, decisión o runbook afectado se actualiza en la misma slice; no se repite sintaxis obvia.
- [ ] **Evidencia enfocada:** se conserva receipt o salida reproducible que prueba el criterio, con SO/versión cuando aplique.
- [ ] **Runtime harness:** se ejecuta el escenario de frontera real y se registra resultado; si no existe frontera runtime, se anota `N/A` con motivo.
- [ ] **Límite de rollback:** se nombran archivos y comportamiento que pueden retirarse sin revertir cambios no relacionados.
- [ ] **Presupuesto de revisión:** la PR contiene como máximo 400 líneas autorales cambiadas y es revisable en 60 minutos; si excede, se divide antes de revisión.
- [ ] **Commit de unidad:** código, tests y docs forman una unidad funcional con Conventional Commit orientado a resultado, no a tipos de archivo.
- [ ] **Sin falso cierre de gate:** mocks, CI genérico, vídeo parcial o evidencia de un solo SO no cierran un gate de plataforma.

## Evidencia mínima por tipo

| Tipo de tarea | Evidencia requerida |
|---|---|
| Rust/core | Test de transición feliz y fallo relevante; harness si toca OS |
| UI | Query accesible, captura/escenario visible, teclado y reduced motion cuando aplique |
| Proxy/API | Contrato HTTP/stream, orden de controles, códigos de error y redacción |
| Persistencia | Reinicio, fallo de lectura/escritura, no persistencia y rollback de store |
| Plataforma | Receipt real en macOS y Windows con foco y clipboard |
| Release | Artefacto identificable, instalación limpia, firma/notarización y rollback |
| Decisión humana | Decisión, fecha, owner, consecuencias, alternativa y deadline de gate |
| Vídeo | 20 segundos, flujo reconocible, sin texto sensible y enlace/hash en evidencia |

## DoD por fase

### Fase 1: Spike de viabilidad

- [ ] Cinco aplicaciones heterogéneas reales en macOS y cinco en Windows pasan captura y reemplazo.
- [ ] No captured text reaches proxy/replacement without a platform-evidenced receipt binding it to the intended source application and port-owned Copy operation; marker changes prove ordering only, and competing/ambiguous writes fail closed.
- [ ] On success, error, timeout, and cancellation, exact-marker restoration preserves every later write; timeout also requires proven cancellation/quiescence or safe attributed late drainage. Unavailable attribution, marker authority, or quiescence preserves current clipboard state and fails the gate.
- [ ] Overlay no roba foco y todas las teclas contractuales llegan por Rust.
- [ ] `1.6` emite un gate all-pass; cualquier ausencia produce fail y bloquea Fases 2–4.
- [ ] Vídeo demostrable de 20 segundos y receipts versionados quedan en evidencia.

### Fase 2: Circuito completo

- [ ] Atajo→captura→proxy→streams autorizados→overlay→reemplazo funciona con fakes o adapters aprobados; Free no solicita `improved` y Pro prueba ambos streams en paralelo.
- [ ] Sesión, entitlement, cuota, validación y cache preceden a proveedor; décima/undécima Free y Pro están probados.
- [ ] Cancelación y stale responses no reemplazan ni habilitan parciales; en requests duales, un stream fallido no invalida el otro.
- [ ] No existe key ni llamada directa de proveedor en cliente; output es `es-ES` según prompts contractuales.
- [ ] Vídeo de 20 segundos demuestra el circuito y referencia tests/receipts.

### Fase 3: Producto presentable

- [ ] Galerada, geometría, motion, reduced motion, marcas, hover y teclas coinciden con decisiones cerradas.
- [ ] Cada estado obligatorio tiene tarea, test y representación independiente.
- [ ] Atajo, settings, tray/menu bar e historial respetan fallos, entitlement y privacidad.
- [ ] El producto se usa keyboard-first en macOS y Windows sin elevar ni mostrar Dock en macOS.
- [ ] Vídeo de 20 segundos demuestra el flujo presentable sin ocultar errores.

### Fase 4: Distribuible

- [ ] macOS está firmado y notarizado; Windows cumple la política de firma aprobada.
- [ ] Instalación limpia, reinstalación/update, launch, quit, cleanup de atajo y permisos pasan en ambos SO.
- [ ] Proxy desplegado tiene configuración validada, TLS, health/readiness, métricas seguras y rollback ensayado.
- [ ] CI rechaza Linux/mobile y ausencia de receipts de cualquiera de los dos SO.
- [ ] Vídeo final de 20 segundos demuestra artefactos instalados y referencia evidence hashes.

## DoD de release

- [ ] Todos los requisitos OpenSpec están trazados a tareas y evidencia aprobada.
- [ ] No quedan riesgos críticos sin mitigación ni decisiones bloqueantes abiertas.
- [ ] Free ofrece exactamente 10 correcciones corregidas/día sin caducidad; Pro cuesta 7,99 EUR/mes o 69 EUR/año y habilita su contrato.
- [ ] Política de privacidad, cache, logs, historial, telemetría y borrado coincide con el comportamiento observado.
- [ ] Artefactos y backend pueden volver a la versión anterior sin migración destructiva ni pérdida de portapapeles/historial.
- [ ] Cada child PR fue revisada contra su padre inmediato; el tracker draft/no-merge es el único que finalmente apunta a `main`.
- [ ] No se incluyeron Linux, mobile, claves en cliente, historial servidor ni vendors no aprobados.

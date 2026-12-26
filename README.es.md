# FPS Booster

**El optimizador de juegos que muestra todo lo que hace.**

[![Última release](https://img.shields.io/github/v/release/sinE800/fps-booster?label=release&color=38bdf8)](https://github.com/sinE800/fps-booster/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/sinE800/fps-booster/ci.yml?branch=main&label=CI)](https://github.com/sinE800/fps-booster/actions/workflows/ci.yml)
[![Licencia: MIT](https://img.shields.io/github/license/sinE800/fps-booster?color=34d399)](LICENSE)
![Windows 10/11 x64](https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6)
![Sin telemetría](https://img.shields.io/badge/telemetry-none-34d399)

**Español** · [English](README.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Português](README.pt.md)

[![Descargar fps-booster-windows-x64.exe](https://img.shields.io/badge/Descargar-Windows%20x64%20.exe-16a34a?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe)

<img src="assets/icon_256.png" width="88" height="88" alt="Icono de FPS Booster">

Una puntuación de preparación transparente, un impulso automático al iniciar el juego y una restauración exacta de cada cambio — incluso tras un fallo. Portable, código abierto (MIT), interfaz en 5 idiomas. Sin telemetría, sin cambios en el registro, sin cerrar aplicaciones, sin FPS inventados.

Optimizador de rendimiento para videojuegos en **Windows 10/11**, escrito en **Rust** con la API Win32 (`windows`) y una interfaz **egui/eframe**.

> **Pruebas, no promesas.**

## ¿Por qué otro optimizador de juegos?

La mayoría de los optimizadores prometen «más FPS» y cambian muchas cosas detrás de un botón verde: cierran aplicaciones, detienen servicios, tocan ajustes del sistema — y rara vez muestran cómo deshacerlo. FPS Booster apuesta por lo contrario: **menos acciones, todas explicadas, siempre reversibles.**

| Lo que garantiza FPS Booster | Qué significa para ti |
| --- | --- |
| **Una puntuación que puedes comprobar** | El índice de preparación sobre 100 procede de 5 criterios medidos. Cada punto se explica; no se inventa ninguna cifra de FPS. |
| **Un plan antes del clic** | La tarjeta Optimizaciones lista lo que cambiará, y la barra de acción solo proyecta la ganancia determinista de puntuación (+15 prioridad, +20 energía). |
| **Restauración exacta** | Antes de cada cambio se guardan la clase de prioridad de CPU y el plan de energía originales. RESTAURAR los devuelve sin cambios. |
| **Recuperación tras un fallo** | El punto de restauración se escribe antes del cambio. Si se cierra FPS Booster o Windows a la fuerza, el siguiente inicio restaura automáticamente el estado original. |
| **Un impulso que no se sale de su carril** | Ninguna aplicación se cierra ni se pausa, ninguna clave del registro se modifica, sin prioridad Tiempo real, sin evasión de anti-cheat, sin telemetría, sin acceso a la red. |
| **Configurar una vez, impulsar siempre** | El juego objetivo, las opciones y el Auto-impulso se recuerdan entre inicios. |
| **Código fuente auditable** | Licencia MIT, compilado en público en GitHub Actions con dependencias bloqueadas, huella SHA-256, atestación de procedencia de la compilación y una comprobación de CI de que ninguna biblioteca de red entra en la compilación de Windows. |

**Pruebas, no promesas:** tras cada impulso, el informe muestra qué cambió, antes → después. ¿Quieres una prueba de la promesa de recuperación? Inicia un impulso, cierra FPS Booster a la fuerza en el Administrador de tareas y vuelve a abrirlo: el aviso de recuperación restaura tu estado original.

### Novedades de la v0.1.0

- **Configurar una vez.** El juego objetivo, las opciones y el Auto-impulso se guardan en `settings.txt` y se restauran en el próximo inicio.
- **Ver el plan.** Un panel «Qué cambiará» lista las operaciones exactas antes de hacer clic, y la proyección de puntuación solo cuenta criterios deterministas.
- **Una identidad más clara.** Icono de la aplicación en el Explorador, la barra de tareas y la ventana, logotipo en la cabecera, indicador en arco de la puntuación, contraste WCAG AA en los botones principales.
- **Siempre a mano.** La barra IMPULSAR/RESTAURAR sigue visible al desplazarse. `Ctrl+B` impulsa, `Ctrl+R` restaura, `F5` actualiza.
- **Más accesible.** La ventana principal expone sus controles a Windows UI Automation mediante AccessKit (aún no verificado con un lector de pantalla).

## Funciones

| Función | FPS Booster v0.1.0 |
| --- | --- |
| **Puntuación de preparación transparente** | Puntuación sobre 100 calculada a partir de 5 criterios medidos (juego en ejecución, prioridad de CPU, plan de energía, memoria disponible, número de procesos). Sin FPS inventados: cada punto se explica. |
| **Plan antes del impulso** | Un panel compacto lista lo que cambiará (prioridad de CPU, plan de energía, limpieza de RAM) y la barra de acción muestra la ganancia determinista proyectada. |
| **Auto-impulso (centinela)** | Eliges el juego una vez. FPS Booster lo vigila, aplica el impulso en cuanto se inicia y restaura en cuanto se cierra. |
| **Preferencias recordadas** | El juego objetivo, las casillas de opciones y el Auto-impulso se guardan localmente (`settings.txt`) y se restauran en el próximo inicio. |
| **Restauración exacta** | La clase de prioridad de CPU original (Inactiva, Por debajo de lo normal, Normal o Por encima de lo normal) y el plan de energía activo original se guardan antes del impulso y se devuelven sin cambios. |
| **Recuperación tras un cierre forzado** | El registro de sesión se escribe antes de cada cambio. Si la aplicación se cierra a la fuerza, falla o sufre un corte de luz, el estado original se restaura automáticamente en el próximo inicio. |
| **Informe de sesión cuantificado** | Tras cada impulso: objetivo, puntuación antes/después, clase de prioridad, plan de energía, working set reducido y memoria disponible. Un clic copia el informe al portapapeles. |
| **Interfaz en 5 idiomas** | Inglés, francés, español, alemán y portugués. Detectado desde Windows, cambiable en la cabecera y recordado entre inicios. |
| **Pensado para el uso diario** | Icono de la aplicación, logotipo en la cabecera, indicador en arco, barra de acción siempre visible, atajos Ctrl+B / Ctrl+R / F5, exposición a Windows UI Automation mediante AccessKit. |
| **Seguridad por diseño** | Ningún proceso cerrado, sin cambios en el registro, sin modo Tiempo real, sin evasión de anti-cheat. |

## Descarga y verificación

El ejecutable Windows x64 se compila de forma nativa (MSVC) mediante GitHub Actions y se publica en las [Releases](https://github.com/sinE800/fps-booster/releases/latest):

- [fps-booster-windows-x64.exe](https://github.com/sinE800/fps-booster/releases/latest/download/fps-booster-windows-x64.exe) — aplicación portable;
- [SHA256SUMS.txt](https://github.com/sinE800/fps-booster/releases/latest/download/SHA256SUMS.txt) — huella SHA-256.

```powershell
# 1. Check the checksum (compare with SHA256SUMS.txt)
Get-FileHash .\fps-booster-windows-x64.exe -Algorithm SHA256
certutil -hashfile .\fps-booster-windows-x64.exe SHA256

# 2. Check the build provenance (GitHub CLI 2.50 or newer)
gh attestation verify .\fps-booster-windows-x64.exe --repo sinE800/fps-booster
```

1. Descarga `fps-booster-windows-x64.exe`.
2. Haz doble clic en el archivo y acepta el aviso de UAC (administrador).
3. Selecciona el proceso del juego, marca las opciones y haz clic en **IMPULSAR**.
4. Para el modo centinela, marca **Auto-impulso (centinela)**: el impulso se iniciará solo en el próximo inicio del juego.

El binario no está firmado digitalmente: Windows SmartScreen puede mostrar un aviso («Más información» → «Ejecutar de todas formas»). La huella y la atestación de procedencia permiten confirmar que el archivo lo compiló el flujo de trabajo de publicación de este repositorio.

Las dependencias están bloqueadas en `Cargo.lock`, pero una recompilación no tiene por qué ser idéntica byte a byte. Usa la huella SHA-256 publicada y la atestación de procedencia como referencia de confianza.

Para publicar una nueva versión, sube `version` en `Cargo.toml`, envía una etiqueta `v*` o ejecuta el flujo de trabajo **Windows Release** desde la pestaña Actions en `main`. El flujo rechaza una etiqueta que no coincida con `Cargo.toml`, una ejecución manual fuera de `main` y cualquier ejecución cuando la Release ya existe; las notas de la versión salen de la sección correspondiente de `CHANGELOG.md`. Primero ejecuta formato, lint y pruebas, luego compila el ejecutable, calcula su huella, atesta la procedencia de la compilación y crea la Release.

## Confianza y verificación

Las Releases de GitHub de `sinE800/fps-booster` son el único canal oficial de descarga. Existen otros proyectos con el mismo nombre que no están relacionados con este repositorio.

| Afirmación | Cómo comprobarla |
| --- | --- |
| Código abierto bajo MIT | Lee `src/` y [LICENSE](LICENSE). |
| Compilado por el flujo de trabajo de este repositorio | Ejecuta `gh attestation verify` y compara la huella SHA-256 con `SHA256SUMS.txt` (ver arriba). |
| Sin acceso a la red | La aplicación no usa ninguna biblioteca de red; la CI lista el árbol de dependencias de Windows (`cargo tree`) y falla si aparece una biblioteca HTTP/TLS/socket. |
| Solo datos locales | [PRIVACY.md](PRIVACY.md) lista los pequeños archivos de texto en `%LOCALAPPDATA%\FPSBooster`. |
| Sin cambios en el registro, sin procesos cerrados, sin prioridad Tiempo real, sin evasión de anti-cheat | Las garantías se describen abajo; las llamadas Win32 y lo que nunca se llama figuran en [SECURITY.md](SECURITY.md). |
| Sin firma de código | El binario no está firmado: SmartScreen puede avisar. No hay certificado que verificar. |

## Cómo se compara FPS Booster

Comprobado en diciembre de 2026 en páginas de proveedores y documentación pública. «No documentado» significa que no se encontró ninguna garantía pública — no demuestra que la función no exista. Los proveedores cambian funciones y precios: compruébalo antes de elegir.

| | FPS Booster v0.1.0 | Process Lasso | Razer Cortex | Smart Game Booster | Wise Game Booster | ISLC |
| --- | --- | --- | --- | --- | --- | --- |
| Licencia / precio | Gratis, MIT (código abierto) | Gratis para uso doméstico; Pro con pago único | Gratis (código cerrado) | Plan gratuito; niveles VIP/SVIP de pago | Gratis (código cerrado) | Gratis (código cerrado) |
| Código abierto | Sí | No | No | No | No | No |
| Función principal | Impulso acotado y reversible + puntuación transparente | Reglas de CPU por proceso, afinidades, ProBalance | Impulso automático de juegos, lanzador, clips | Optimización todo en uno, controladores, herramientas de red | Limpieza en un clic: cierra aplicaciones, detiene servicios | Vacía la lista de espera (standby) |
| Cierra o pausa aplicaciones en segundo plano | Nunca | No | Sí (detiene procesos no esenciales mientras se juega) | Sí (función premium) | Sí | No |
| Impulso automático al iniciar el juego | Sí (juego objetivo; restaura al cerrar) | Reglas por proceso + ProBalance (siempre activo) | Sí (auto-boost al iniciar el juego) | No documentado | No | Funciona continuamente con umbrales |
| Puntuación sobre 100 con explicaciones | Sí (5 criterios medidos) | No | No | No | No | No |
| Restauración exacta de la clase de prioridad y el plan de energía originales | Sí, guardados antes del cambio | No documentado | Restauración automática al terminar de jugar (detalles no documentados) | No documentado | No documentado | No aplica |
| Recuperación en el siguiente inicio tras un fallo o cierre forzado | Sí (registro de escritura anticipada) | No documentado | No documentado | No documentado | No documentado | No aplica |

### Qué herramienta para qué tarea

- **Afinidad de CPU por proceso, reglas de prioridad y ProBalance:** Process Lasso.
- **Lanzador de juegos, detención automática de aplicaciones en segundo plano y clips:** Razer Cortex.
- **Suite todo en uno con actualizaciones de controladores y herramientas de red:** Smart Game Booster (niveles de pago).
- **Limpieza de la lista de espera (standby):** ISLC.
- **Una herramienta pequeña y auditable que puntúa la preparación, muestra su plan, impulsa automáticamente tu juego objetivo y devuelve exactamente lo que cambió:** FPS Booster.

FPS Booster nunca cierra aplicaciones ni cambia el registro, y solo restaura sus propios cambios. Muchos jugadores pueden usarlo junto a las herramientas anteriores.

Fuentes: [Razer Cortex Booster](https://www.razer.com/cortex/booster), [Process Lasso free vs Pro](https://processlasso.org/help/free-vs-pro), [Smart Game Booster manual](https://www.itopsoftware.com/user-manual/sgb), [Wise Game Booster](https://www.wisecleaner.com/wise-game-booster.html), [Wagnardsoft ISLC](https://www.wagnardsoft.com/).

---

## Idiomas de la interfaz

La interfaz, los registros, los mensajes de error, los consejos de preparación, los nombres de los planes de energía, el informe de sesión y el informe copiado están disponibles en:

- **English** (`en`)
- **Français** (`fr`)
- **Español** (`es`)
- **Deutsch** (`de`)
- **Português** (`pt`)

Funcionamiento:

- En el primer inicio, FPS Booster lee el idioma de visualización de Windows (`GetUserDefaultUILanguage`); los idiomas no admitidos usan el inglés.
- Cambia el idioma en cualquier momento con el selector junto a la versión en la cabecera. Las etiquetas, la puntuación de preparación, el informe del último impulso, los indicadores de estado activo y el aviso de recuperación se actualizan al instante. Las líneas del registro ya escritas se quedan tal como se registraron. Una línea del registro confirma el cambio.
- La elección se guarda en `%LOCALAPPDATA%\FPSBooster\language.txt` y se restaura en el próximo inicio. Si la preferencia no se puede guardar, se registra un aviso en lugar de fallar en silencio.
- La documentación en GitHub está disponible en inglés ([README.md](README.md)) y en los otros cuatro idiomas: [Français](README.fr.md), [Español](README.es.md), [Deutsch](README.de.md), [Português](README.pt.md).

---

## Cómo funcionan las optimizaciones

### Puntuación de preparación (`src/optimizer/diagnostic.rs`)

La tarjeta **Puntuación de preparación** muestra una valoración sobre **100 puntos** y cinco indicadores detallados:

| Criterio | Puntos máx. | Escala |
| --- | ---: | --- |
| Juego objetivo en ejecución | 25 | 25 si hay al menos un proceso del juego objetivo activo |
| Prioridad de CPU del juego | 15 | 15 si el juego objetivo se ejecuta en `HIGH_PRIORITY_CLASS` (0 sin objetivo en ejecución o para un juego anti-cheat de la lista) |
| Plan de energía | 20 | 20 si «Alto rendimiento» o «Rendimiento máximo» está activo |
| Memoria disponible | 25 | 25 desde 50 % libre, 18 desde 35 %, 10 desde 20 %, si no 3; 0 si no se puede leer la memoria |
| Número de procesos | 15 | 15 de 1 a 120 procesos, 10 hasta 180, 5 hasta 260, si no 2; 0 si la lista está vacía |

- Los consejos ordenados por ganancia potencial explican qué hacer para mejorar la puntuación; se muestran los cuatro mejores consejos.
- La memoria física se lee con `GlobalMemoryStatusEx` y el plan de energía activo con `PowerGetActiveScheme`.
- La prioridad de CPU se lee de la lista de procesos ya recopilada: sin instantánea adicional durante una actualización ni durante un ciclo del Auto-impulso.
- La puntuación es un indicador del estado del sistema. No es una medición de FPS en juego y no garantiza una ganancia de FPS.
- Un juego protegido por Vanguard o Easy Anti-Cheat se señala: la prioridad de CPU no se fuerza y no se intenta ningún contorno.

### Prioridad de CPU (`src/optimizer/process.rs`)

- Los procesos se enumeran con `CreateToolhelp32Snapshot`, `Process32FirstW` y `Process32NextW`.
- `set_high_priority("game.exe")` aplica **`HIGH_PRIORITY_CLASS`**. Un proceso que ya está en prioridad alta o en tiempo real no se toca (nunca se rebaja).
- Los juegos protegidos conocidos (Vanguard, Easy Anti-Cheat) se rechazan **antes** de abrir cualquier proceso. Los componentes anti-cheat conocidos (`vgc.exe`, `EasyAntiCheat.exe`, etc.) se rechazan antes de cualquier llamada.
- Tras `OpenProcess`, el nombre del ejecutable se comprueba de nuevo con `QueryFullProcessImageNameW`: si Windows reutilizó el PID para otro proceso, ese proceso se omite.
- La clase de prioridad original (Inactiva, Por debajo de lo normal, Normal o Por encima de lo normal) se guarda en el registro de sesión y se restaura con **RESTAURAR**, al cerrar o durante la recuperación. Si la clase es desconocida, la restauración usa `NORMAL_PRIORITY_CLASS`.
- **`REALTIME_PRIORITY_CLASS` nunca se usa**: ninguna función pública permite solicitarla ni restaurarla.
- Los identificadores Win32 se cierran automáticamente (`OwnedHandle`, RAII).
- Ante `ERROR_ACCESS_DENIED` (código 5), el software no intenta ningún contorno: la denegación se clasifica y se comunica.
- La puntuación de preparación y el centinela reutilizan una sola instantánea de procesos por ciclo.

### Energía (`src/optimizer/power.rs`)

- El plan de energía activo se lee con `PowerGetActiveScheme` **antes** de cualquier cambio. Si no se puede leer, el cambio se rechaza (ningún impulso sin punto de restauración).
- `best_performance_plan()` enumera los planes instalados (`PowerEnumerate`) y luego elige:
  1. **Alto rendimiento** (`8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c`) si está instalado;
  2. si no, **Rendimiento máximo** (`e9a42b02-d5df-448d-aa00-03f14749eb61`) si está instalado;
  3. si no, devuelve un error claro (`PowerPlanUnavailable`).
- Si el plan de rendimiento ya está activo, no se cambia nada, no se cuenta nada como aplicado y FPS Booster no se apropia del plan.
- En caso contrario, el GUID original se escribe en el registro de sesión antes de la activación; después **RESTAURAR**, el cierre o la recuperación vuelven a activar ese plan exacto (incluso un plan personalizado). Los registros de sesión antiguos sin GUID vuelven a **Equilibrado** (Balanced).
- El software no crea, duplica ni elimina planes.

> En algunos portátiles (Modern Standby), «Alto rendimiento» no se ofrece. Puedes crear «Rendimiento máximo» una vez con `powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61` y luego reiniciar FPS Booster.

### Limpieza de memoria (`src/optimizer/memory.rs`)

- `clean_background_memory(exclude_exe)` reduce el working set de los procesos en segundo plano con **`EmptyWorkingSet`**, sin cerrar nunca un proceso.
- Solo se reducen los procesos con al menos **64 MiB** de working set: por debajo de eso no hay nada medible que ganar.
- Siempre ignorados: el juego objetivo, FPS Booster, los procesos críticos del sistema (`System`, `Registry`, `csrss.exe`, `lsass.exe`, `dwm.exe`, etc.), los shells interactivos (`explorer.exe`, `StartMenuExperienceHost.exe`, `ShellExperienceHost.exe`, `SearchHost.exe`, `ApplicationFrameHost.exe`) y los componentes anti-cheat.
- El nombre del ejecutable se comprueba tras abrir cada proceso (reutilización de PID).
- **La ganancia es una estimación.** El valor mostrado es la suma de las reducciones del working set medidas antes y después con `GetProcessMemoryInfo`. Las páginas compartidas pueden contarse en varios procesos y Windows puede recargar páginas desde la lista de espera (standby) o el archivo de paginación. El informe también muestra la **memoria física disponible antes → después** (`GlobalMemoryStatusEx`), que puedes comprobar en el Administrador de tareas.
- Las denegaciones de acceso se cuentan; los demás procesos accesibles se tratan con normalidad. Solo se devuelve un error cuando no se pudo reducir nada, se denegaron algunos accesos y no se omitió ningún proceso por ser pequeño.

### Recuperación tras un cierre forzado (`src/optimizer/session.rs`)

- El estado mínimo se escribe **antes** de cada cambio (write-ahead) en `%LOCALAPPDATA%\FPSBooster\session.txt`. Si el registro no se puede escribir, la optimización se omite: no se hace ningún cambio sin punto de restauración.
- El archivo solo contiene: versión, nombre del proceso objetivo, clase de prioridad anterior, indicador de energía activa y el GUID del plan de energía original. El formato actual es la versión 2; los registros de la versión 1 se siguen leyendo.
- Las escrituras son atómicas: un archivo temporal en la misma carpeta, `sync_all` y luego un renombrado. Se rechazan los enlaces simbólicos y los puntos de análisis (reparse points) en la carpeta y en el archivo. La carpeta de datos se obtiene con `SHGetKnownFolderPath(FOLDERID_LocalAppData)`; no hay alternativa `%TEMP%`.
- Tras una restauración completa, el archivo se elimina.
- **En el siguiente inicio tras un cierre forzado** (Administrador de tareas, fallo, corte de luz), FPS Booster detecta el archivo y:
  1. reactiva el plan de energía original;
  2. restaura la clase de prioridad original si el objetivo sigue en ejecución (si no, la prioridad se considera restaurada);
  3. muestra el aviso de recuperación y registra la operación;
  4. borra el archivo si todo ha ido bien. Si falla en parte, el archivo se conserva para reintentar en el próximo inicio y el aviso se muestra como advertencia.
- Un archivo ilegible, demasiado grande o de una versión no admitida **no se elimina**: se renombra a `session.bad` (o `session.bad.<timestamp>` si ese nombre ya existe) y se muestra un aviso. No se hace ninguna restauración automática desde un archivo no válido.
- El archivo permanece local en la máquina y nunca se envía por la red.

### Informe de sesión

- Tras cada impulso, una tarjeta **Informe del último impulso** resume: objetivo, puntuación de preparación antes → después, prioridad de CPU, plan de energía (con el plan anterior), working set reducido con la memoria disponible antes → después; aparece una fila de resultado cuando no se aplicó nada.
- El informe se construye a partir de datos neutros, por lo que al cambiar el idioma se vuelve a mostrar; la próxima vez que pulses **Copiar informe** se usará el nuevo idioma.
- El botón **Copiar informe** pone texto listo para compartir en el portapapeles. **Ocultar** pliega la tarjeta; **Mostrar informe** la vuelve a mostrar. El informe cubre solo el último impulso (RESTAURAR no crea ninguno).
- El informe indica las garantías: ningún proceso cerrado, sin cambios en el registro, restauración exacta disponible.

### Ajustes rápidos

Cuatro botones rellenan las casillas con un clic:

- **Competitivo**: prioridad de CPU + plan de energía + limpieza de RAM;
- **CPU + RAM**: prioridad de CPU + limpieza de RAM, sin tocar el plan de energía;
- **Solo energía**: solo plan de energía de alto rendimiento;
- **Solo RAM**: solo reducción del working set.

Las opciones quedan bloqueadas durante una operación y mientras haya un impulso activo, para evitar cualquier estado incoherente.

### Preferencias recordadas (`src/settings.rs`)

- El juego objetivo, las tres casillas de opciones y el Auto-impulso se guardan en `%LOCALAPPDATA%\FPSBooster\settings.txt` (formato `key=value`, `version=1`).
- El archivo se lee con un límite de 1 KiB y se escribe de forma atómica (archivo temporal, `sync_all`, cambio de nombre) mediante el mismo almacenamiento seguro que el registro de sesión; se rechazan enlaces y puntos de análisis.
- Una versión ausente o no compatible da los valores predeterminados (prioridad de CPU, plan de energía y limpieza de RAM marcados; Auto-impulso desactivado). Los valores no válidos se ignoran y un objetivo guardado se valida como cualquier nombre de proceso.
- Si el archivo no se puede escribir, se registra un aviso y la aplicación conserva las opciones de la sesión actual.
- Solo se guardan las preferencias: el estado activo del impulso sigue en `session.txt`, que controla la restauración exacta.

### Vista previa del plan y puntuación proyectada

- En reposo, la tarjeta Optimizaciones muestra **Qué cambiará**: prioridad de CPU (`objetivo → prioridad alta`, ya alta, u omitida para un juego protegido), plan de energía (cambio, ya optimizado, u omitido cuando no hay ningún plan de alto rendimiento instalado) y limpieza de RAM (estimación, sin cerrar aplicaciones).
- La barra de acción muestra **Después del impulso: X / 100 puntos (+N)** solo para criterios deterministas: `+15` cuando el juego objetivo está en ejecución, no está protegido y no tiene ya prioridad alta, y `+20` cuando hay un plan de alto rendimiento instalado y no está activo. Los puntos de memoria y de número de procesos nunca se proyectan.
- Atajos de teclado: `Ctrl+B` impulsa, `Ctrl+R` restaura, `F5` actualiza. Se ignoran mientras un campo de texto tiene el foco o hay una operación en curso. Pasar el ratón sobre un botón IMPULSAR deshabilitado explica qué falta.

---

## Uso

### Impulso manual

1. Inicia el juego.
2. Inicia FPS Booster y acepta el aviso de UAC.
3. Elige el idioma en la cabecera si es necesario.
4. Busca y selecciona el proceso del juego (por ejemplo `cs2.exe`). Usa **Sin objetivo** para borrar la selección.
5. Marca las optimizaciones deseadas (o pulsa un ajuste rápido). El panel «Qué cambiará» y la puntuación proyectada se actualizan; haz clic en **IMPULSAR** (o pulsa `Ctrl+B`).
6. Lee la puntuación de preparación y el informe de sesión: cada paso muestra `OK` o `ERROR` en el registro.
7. Haz clic en **RESTAURAR** (o pulsa `Ctrl+R`) o cierra la aplicación para volver a la clase de prioridad y al plan de energía originales.

### Impulso automático (centinela)

1. Selecciona el juego objetivo y marca las opciones deseadas.
2. Marca **Auto-impulso (centinela)**. El registro confirma la vigilancia. El objetivo, las opciones y el Auto-impulso se guardan y se restauran en el próximo inicio.
3. Inicia el juego: el impulso se aplica automáticamente.
4. Cierra el juego: FPS Booster restaura automáticamente la clase de prioridad y el plan de energía originales.
5. Para detener la vigilancia, restaura si es necesario y desmarca el Auto-impulso.

El Auto-impulso consulta la lista de procesos cada 1,2 s aproximadamente solo cuando la casilla está marcada. Se hace un intento por inicio del juego: un fallo (por ejemplo anti-cheat) no entra en bucle.

---

## Seguridad, privacidad y límites

- **Sin evasión de anti-cheat.** Una denegación de acceso se registra, no se fuerza. Las listas de juegos protegidos por Vanguard/Easy Anti-Cheat **no son exhaustivas**; solo mejoran los mensajes de error y el rechazo temprano. Un juego no listado sigue protegido igual: la denegación de acceso se comunica sin nombre de anti-cheat.
- **Sin modo Tiempo real, sin cierre de procesos, sin cambios en el registro.**
- La limpieza de RAM es una acción puntual: Windows recarga las páginas según sea necesario. Los procesos críticos del sistema, los shells interactivos y el juego objetivo nunca se tocan. La cifra mostrada es una estimación del working set; comprueba la memoria disponible antes → después para tener un valor verificable.
- El plan de energía y la clase de prioridad de CPU se restauran al cerrar normalmente. Tras un cierre forzado, el registro de sesión los restaura automáticamente en el próximo inicio. Si ese inicio no ocurre, el plan de alto rendimiento puede seguir activo mientras tanto: también puedes poner «Equilibrado» manualmente en Windows.
- Si el plan de energía original se eliminó mientras tanto, la restauración falla limpiamente, el registro de sesión se conserva y el aviso de recuperación informa del fallo.
- Si una restauración de prioridad se rechaza de forma persistente (acceso denegado), el objetivo deja de seguirse y un aviso explica que el proceso conserva su prioridad actual hasta que se cierre. Esto impide que RESTAURAR quede bloqueado.
- La puntuación de preparación es un indicador del estado del sistema (objetivo, prioridad, energía, memoria, procesos). No es una medición de FPS en juego y no garantiza una ganancia de FPS.
- **Archivos locales:** `%LOCALAPPDATA%\FPSBooster\session.txt` contiene el nombre del proceso objetivo, la clase de prioridad anterior y el GUID del plan de energía; `language.txt` contiene el código de idioma de dos letras; `settings.txt` contiene el juego objetivo, las casillas de opciones y el indicador de Auto-impulso. Ninguno de estos archivos está cifrado ni firmado. Editar `session.txt` solo puede solicitar acciones que la aplicación ya realiza como administrador (una clase de prioridad inferior a Alta, un cambio de plan de energía); editar `settings.txt` solo preselecciona opciones. Todos los archivos se recrean de forma segura; los registros de sesión no válidos se ponen en cuarentena como `session.bad`. Consulta [PRIVACY.md](PRIVACY.md).
- **Sin telemetría, sin acceso a la red.**

### Límites de accesibilidad

- La ventana principal está expuesta a **Windows UI Automation mediante AccessKit** (la función `accesskit` de eframe): los lectores de pantalla pueden descubrir sus etiquetas y controles. Esto **aún no se ha verificado con Narrador ni NVDA**; los informes son bienvenidos.
- Los botones IMPULSAR y RESTAURAR usan fondos verde oscuro/naranja con texto blanco (contraste ≈ 5:1, WCAG AA). El texto informativo usa 13 px o más; el botón IMPULSAR deshabilitado es gris con texto gris en lugar de verde brillante.
- El tema es solo oscuro; no hay tema claro ni tema de alto contraste.
- Teclado: Tab se mueve entre controles, Intro/Espacio los activa; `Ctrl+B`, `Ctrl+R` y `F5` activan impulso, restauración y actualización. La navegación completa por teclado y los contornos de foco no están diseñados a medida.

---

## Compilación y pruebas

Requisitos: Rust **1.95 o más reciente** (el MSRV del proyecto, también requerido por eframe 0.38.1) y, en Windows, las herramientas de compilación MSVC (Visual Studio Build Tools con el SDK de Windows).

```powershell
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo run --locked --release
```

El ejecutable se genera en `target\release\fps-booster.exe`. Windows muestra un aviso de elevación UAC al iniciar.

Las dependencias están bloqueadas en `Cargo.lock` (versionado en el repositorio); la CI compila con `--locked` y Rust 1.95.0. Dependencias principales (`Cargo.toml`):

```powershell
cargo add eframe@0.38.1 --no-default-features -F glow,default_fonts,accesskit
cargo add windows@0.101.0 -F Win32_Foundation,Win32_Security,Win32_System_Threading,Win32_System_Diagnostics_ToolHelp,Win32_System_ProcessStatus,Win32_System_Power,Win32_System_Registry,Win32_System_SystemInformation,Win32_System_Com,Win32_UI_Shell,Win32_UI_WindowsAndMessaging,Win32_Globalization
cargo add --build embed-resource@3.0.12
```

Las pruebas unitarias se ejecutan en Windows (llaman a API Win32 y escriben en una carpeta temporal): umbrales de la puntuación, ganancia y puntuación proyectadas, orden de los consejos, lectura y escritura del registro de sesión y de las preferencias, almacenamiento atómico, validación de nombres de proceso y clases de prioridad, rechazo de anti-cheat, nombres de planes de energía, exhaustividad y marcadores de posición de las 5 tablas de idioma, y presentación localizada del informe y de la recuperación.

### Integración continua

- `.github/workflows/ci.yml` se ejecuta al enviar cambios a `main`, en las solicitudes de extracción (pull requests), en ejecuciones manuales y en una programación semanal (solo auditoría):
  - Trabajo de Windows: `cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, compilación de release, y después una comprobación del árbol de dependencias (`cargo tree -e normal` para `x86_64-pc-windows-msvc`, falla si aparece una biblioteca HTTP/TLS/socket).
  - Trabajo de auditoría: `cargo audit` mediante `rustsec/audit-check`, con `checks: write` e `issues: write`.
- `.github/workflows/windows-release.yml` ejecuta formato, lint y pruebas, compila con `--locked --release`, crea `SHA256SUMS.txt`, atesta la procedencia de la compilación, sube el artefacto y publica la Release a partir de la sección correspondiente de `CHANGELOG.md`; la ejecución manual solo se permite desde `main`.
- Los flujos de trabajo fijan las GitHub Actions por SHA de commit, usan `persist-credentials: false` en el checkout, mantienen `contents: read` a nivel de flujo de trabajo y conceden `contents: write` solo al trabajo de publicación. Dependabot vigila Cargo y GitHub Actions cada semana, agrupados.
- Runner: `windows-2022` (fijado) con Rust `1.95.0`.

### Elevación de administrador (UAC)

- [`assets/app.manifest`](assets/app.manifest) declara `requestedExecutionLevel level="requireAdministrator"`, la compatibilidad con Windows 10/11 y el reconocimiento de DPI.
- [`assets/app.rc`](assets/app.rc) referencia este manifiesto como recurso `RT_MANIFEST` (ID 1).
- [`build.rs`](build.rs) compila y enlaza este recurso con `embed-resource`.

En un equipo Windows, un fallo al incrustar el manifiesto detiene la compilación: no se genera ningún binario sin la solicitud de UAC. Al compilar de forma cruzada desde Linux sin `windres`/`llvm-rc`, la compilación solo muestra un aviso (ver «Verificación cruzada»).

### Verificación cruzada (Linux)

```bash
rustup target add x86_64-pc-windows-gnu
cargo check --locked --target x86_64-pc-windows-gnu
cargo clippy --locked --target x86_64-pc-windows-gnu --all-targets -- -D warnings
cargo build --locked --release --target x86_64-pc-windows-gnu
```

Sin `x86_64-w64-mingw32-windres` ni `llvm-rc`, el manifiesto no se incrusta durante la compilación cruzada y `build.rs` muestra un aviso. Con una herramienta de recursos (por ejemplo llvm-mingw en `PATH`), el manifiesto se compila y una compilación completa puede producir el `.exe`. Las pruebas unitarias necesitan un host Windows (o Wine); se ejecutan en la CI en `windows-2022`.

---

## Estructura del proyecto

```text
fps-booster/
├── .github/
│   ├── dependabot.yml        # Weekly Cargo and GitHub Actions updates
│   ├── ISSUE_TEMPLATE/       # Bug report, feature request, protected game forms
│   ├── pull_request_template.md
│   └── workflows/
│       ├── ci.yml            # fmt, clippy, tests, build, no-network check, cargo audit
│       └── windows-release.yml  # MSVC build, checksum, provenance, Release
├── assets/
│   ├── app.manifest          # UAC requireAdministrator, DPI, Windows 10/11
│   ├── app.ico               # Multi-size application icon (16, 32, 48, 256)
│   ├── app.rc                # RT_MANIFEST, ICON and VERSIONINFO resources
│   ├── icon_64.rgba          # Raw 64x64 RGBA for the window icon and header logo
│   └── icon_256.png          # Icon preview used in the README
├── src/
│   ├── main.rs               # eframe entry point, single instance, window icon
│   ├── settings.rs           # Remembered target, options and Auto-boost
│   ├── storage.rs            # Known folder, atomic writes, bounded reads, link refusal
│   ├── i18n/                 # Language enum, keys (+ ALL lists), preference file, 5 tables
│   │   └── mod.rs, keys.rs, en_ui.rs, en_msg.rs, fr_ui.rs, fr_msg.rs,
│   │       es_ui.rs, es_msg.rs, de_ui.rs, de_msg.rs, pt_ui.rs, pt_msg.rs
│   ├── ui/
│   │   ├── mod.rs            # eframe::App implementation and panels
│   │   ├── app.rs            # State, recovery, Auto-boost, orchestration
│   │   ├── cards.rs          # Header, recovery banner, target game, readiness score
│   │   ├── options.rs        # Presets, options and Auto-boost
│   │   ├── controls.rs       # Action button, active chips, report and log
│   │   ├── model.rs          # Neutral outcomes, report/recovery rendering, formatting
│   │   ├── style.rs          # Styles and visual components
│   │   └── worker.rs         # Worker thread (write-ahead session, priority, power, RAM)
│   └── optimizer/
│       ├── mod.rs            # Localized typed errors, RAII, Win32 conversions
│       ├── diagnostic.rs     # Readiness score (pure scoring functions + tests)
│       ├── process.rs        # Processes, priority classes, image check, anti-cheat
│       ├── power.rs          # Power plans, saved original GUID
│       ├── memory.rs         # Working set reduction and available memory before/after
│       └── session.rs        # Versioned session log, atomic storage, quarantine
├── build.rs                  # UAC manifest, icon and version resources integration
├── tools/
│   └── make_icon.py          # Generates the icon files (no third-party library)
├── Cargo.toml / Cargo.lock   # Dependencies locked (Rust 1.95)
├── CHANGELOG.md              # Version history
├── SECURITY.md               # Private vulnerability reporting, API audit card
├── PRIVACY.md                # No data collection, list of local files
├── CONTRIBUTING.md           # Build, checks, i18n rules
├── LICENSE                   # MIT
├── README.md                 # English
├── README.fr.md              # Français
├── README.es.md              # Español
├── README.de.md              # Deutsch
└── README.pt.md              # Português
```

## Historial de cambios y licencia

- [CHANGELOG.md](CHANGELOG.md) enumera los cambios de v0.1.0, v1.3.1, v1.3.0, v1.2.0, v1.1.0 y v1.0.0.
- Problemas de seguridad: consulta [SECURITY.md](SECURITY.md). No abras una incidencia pública para una vulnerabilidad.
- Contribuciones: consulta [CONTRIBUTING.md](CONTRIBUTING.md).
- Licencia: [MIT](LICENSE).

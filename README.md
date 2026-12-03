# ❄️ Configuración de NixOS

Una configuración modular de NixOS que utiliza **Flakes** (sin Home Manager),
con Hyprland, niri, MangoWM, QuickShell, compatibilidad con NVIDIA,
herramientas para videojuegos y paquetes de desarrollo.

Este repositorio está adaptado a mi propio PC. **Adáptalo a tu máquina con
`./install-nix-home.sh` antes de aplicarlo.** Mis dotfiles de escritorio
se mantienen por separado en
[oozedots](https://github.com/oozeux/oozedots).

## Qué incluye

- **Gestores de ventanas:** Hyprland, niri y MangoWM.
- **Escritorio:** QuickShell, herramientas de bloqueo e inactividad, fondos
  de pantalla, capturas, utilidades del portapapeles y temas.
- **Sistema:** PipeWire, Bluetooth, NetworkManager, Flatpak, polkit y QEMU.
- **Gráficos:** controladores NVIDIA y configuración de OBS/CUDA. Puede haber
  una alternativa para AMD en los módulos.
- **Videojuegos:** Steam con Millennium, Lutris, herramientas de Wine/Proton,
  MangoHud y Prism Launcher.
- **Aplicaciones:** navegadores, comunicación, desarrollo, terminal,
  administración de archivos y herramientas multimedia, organizadas por
  categorías en `modules/`.
- **Instalador:** una interfaz gráfica de QuickShell para editar archivos Nix
  compatibles, revisar cambios y compilar, probar y aplicar la configuración.

## Antes de instalar

Esta es una nueva version de mi configuración recomiendo renombrar la configuracion anterior y comenzar con esta desde el script de instalacion con el mismo nombre de carpeta nix-home.

Requisitos:

- Una instalación existente de **NixOS 26.05** con acceso a internet.
- Arquitectura `x86_64-linux` y UEFI.
- Git. Los flakes se habilitan solos durante la ejecución si hace falta.

## Instalación

```bash
git clone https://github.com/oozeux/nix-home.git ~/nix-home
cd ~/nix-home
chmod +x install-nix-home.sh
./install-nix-home.sh
```

El instalador es interactivo: detecta los datos de tu equipo, te los
muestra junto con el cambio exacto que haría (diff) y pregunta antes de
aplicarlo. Cada archivo editado se respalda en
`~/.local/share/nix-home/backups`.

| Fase | Qué hace |
|---|---|
| Revisando | Comprueba NixOS, UEFI, git, sudo y flakes. |
| Usuario | Reemplaza `oozenix` por tu usuario (y su carpeta `/home`) y ajusta el nombre visible. |
| Equipo | Cambia `networking.hostName` y el nombre del equipo en `flake.nix`. |
| Sistema | Propone la zona horaria, el idioma y el teclado detectados. |
| Hardware | Activa solo el módulo de GPU que corresponde (NVIDIA o AMD), ajusta CUDA en OBS y regenera `hardware-configuration.nix`. |
| Compilar | Registra archivos nuevos en git, ejecuta `dry-build` y te deja elegir `boot`, `test` o `switch`. |
| Opcional | Abre el [instalador gráfico](#instalador-gráfico) de paquetes. |

Opciones: `--no-apply` personaliza sin compilar ni aplicar; `--yes` usa las
respuestas sugeridas y nunca aplica el sistema.

`system.stateVersion` no se toca.

### Instalación manual

1. `sudo nixos-generate-config --show-hardware-config > hardware-configuration.nix`
2. Sustituye `oozenix` por tu usuario (`grep -RIn --exclude-dir=.git 'oozenix' .`)
   y revisa `modules/core/networking.nix`, `flake.nix` y los módulos de GPU.
3. `git add` de los archivos nuevos (los flakes solo ven lo registrado en git).
4. `sudo nixos-rebuild dry-build --flake .#nixos` y después `switch`.

## Actualización

```bash
cd ~/nix-home
chmod +x update-nix-home.sh
./update-nix-home.sh
```

| Paso | Qué hace |
|---|---|
| Revisando | Consulta el remoto y lista los commits nuevos. |
| Repositorio | Aparta tus cambios (stash), actualiza y los reaplica. Si hay conflicto, el repositorio queda limpio y tus cambios siguen en el stash. |
| Tus valores | Restaura tu `hardware-configuration.nix` y reaplica usuario, equipo, zona horaria, idioma, teclado y GPU guardados por el instalador, también en archivos nuevos. |
| Dependencias | Opcional: `nix flake update`. |
| Compilar | Igual que en la instalación. |

Si tus cambios locales no se pueden mezclar con la versión nueva, el archivo
queda con la versión nueva y tus líneas se añaden al final como comentario
`# ── Cambios locales … ──` (sin marcadores de conflicto). Además se guarda una
copia en la carpeta de respaldos y el stash se conserva. El actualizador
se detiene antes de compilar si encuentra marcadores de conflicto.

Opciones: `--check` solo informa; `--deps` actualiza también `flake.lock`;
`--no-apply` omite la compilación; `--force` continúa sin commits nuevos;
`--yes` usa las respuestas sugeridas.

Los valores guardados están en `~/.local/share/nix-home/state`. Si algo
deja de funcionar: `sudo nixos-rebuild switch --rollback`.

Si descargaste el repositorio como ZIP, el actualizador no funciona
(no hay git): clónalo para recibir actualizaciones.


## Actualización Manual

Para obtener los últimos cambios de este repositorio sin perder tus propias
modificaciones de forma manual (nombre de usuario, configuración de hardware, etc.):

```bash
cd ~/nix-home
git stash            # guarda tus cambios locales
git pull             # descarga la versión más reciente
git stash pop        # vuelve a aplicar tus cambios
```

Si `git stash pop` informa de conflictos, abre los archivos marcados,
conserva los valores que correspondan a tu máquina y después ejecuta
`git add` sobre ellos.

Luego revisa los cambios y aplica la configuración:

```bash
git diff HEAD@{1} -- flake.lock     # opcional: muestra qué entradas cambiaron
sudo nixos-rebuild dry-build --flake .#nixos
sudo nixos-rebuild switch --flake .#nixos
```

Notas:

- Si la actualización añade archivos nuevos que mencionan `oozenix`, 

Averigua tu nombre de usuario actual:

```bash
whoami
```

Sustituye el nombre de ejemplo `oozenix` por el tuyo en todos los lugares
donde esté escrito directamente (principalmente en `modules/core/users.nix`
y `modules/virtualization/qemu.nix`). Para encontrar todas las apariciones desde la raíz del
repositorio, ejecuta:

```bash
grep -RIn --exclude-dir=.git 'oozenix' .
```

No reemplaces todas las coincidencias a ciegas: comprueba si cada aparición
es un nombre de usuario, una ruta (`/home/oozenix`) o una cadena sin relación.

- Si descargaste el repositorio como ZIP en lugar de clonarlo, `git pull` no
  estará disponible. Descarga el ZIP nuevo y copia sobre él tus archivos
  modificados (`hardware-configuration.nix`, `modules/core/users.nix`,
  etc.), o cambia a `git clone` para facilitar futuras
  actualizaciones.
- Si algo deja de funcionar, vuelve a la generación anterior con
  `sudo nixos-rebuild switch --rollback`.

## Módulos opcionales y compositores

Un módulo inactivo lleva `_` al inicio del nombre (`_suwayomi.nix`) y la carga
automática lo ignora. Activarlo es quitar el `_`. Los módulos que necesitan un
input extra (MangoWM, Umbriel) también descomentan su bloque en `flake.nix`.

- Catálogo: `scripts/modules.conf`, una línea por módulo:
  `grupo|id|ruta (activo)|default|etiqueta|descripción|input`.
- Instalador de terminal: pregunta por compositores y módulos opcionales;
  `./install-nix-home.sh --modules` solo repasa esta parte.
- Instalador gráfico: pestaña **Módulos** (Ctrl+2), con selector de GPU.
  CLI equivalente: `modules`, `module-set <repo> <id> on|off`, `gpu`, `gpu-set`.
- El actualizador reaplica tu selección guardada (`mod_<id>` en el archivo de
  estado) y avisa de módulos nuevos del catálogo.
- Hyprland y OozeLogin forman la base y no se desactivan.

Para añadir uno: crea el archivo en `modules/` y una línea en `modules.conf`.

## Comandos habituales

Ejecuta estos comandos desde el directorio del repositorio.

| Comando | Función |
|---|---|
| `nix flake update` | Actualiza las entradas del flake y vuelve a generar `flake.lock`. Ejecútalo solo si quieres actualizar las dependencias y revisa primero los cambios. |
| `sudo nixos-rebuild dry-build --flake .#nixos` | Comprueba si la configuración se puede compilar sin activarla. |
| `sudo nixos-rebuild build --flake .#nixos` | Compila la configuración del sistema sin activarla. |
| `sudo nixos-rebuild test --flake .#nixos` | Activa la configuración temporalmente; no se convertirá en la configuración predeterminada de arranque. |
| `sudo nixos-rebuild switch --flake .#nixos` | Compila y activa la configuración, y la establece como la generación actual del sistema. |
| `sudo nixos-rebuild boot --flake .#nixos` | Compila la configuración y la establece como predeterminada para el siguiente arranque, sin activarla ahora. |
| `sudo nixos-rebuild switch --rollback` | Vuelve a la generación anterior del sistema. |
| `git status --short` | Muestra los archivos modificados y los que aún no están registrados en Git. |
| `git diff` | Revisa los cambios que todavía no se han añadido al índice. |

**Consejo:** Los cambios en el compositor, el gestor de pantalla o la pantalla
de inicio de sesión pueden cerrar tu sesión gráfica. Aplícalos desde una TTY
o utiliza `sudo nixos-rebuild boot --flake .#nixos` y reinicia. Si la pantalla
de inicio de sesión falla, cambia a otra TTY (`Ctrl+Alt+F2`) y ejecuta
`sudo nixos-rebuild switch --rollback`.

## Instalador gráfico

El directorio `installer/` contiene una interfaz gráfica de QuickShell para
administrar los archivos `.nix` compatibles de este repositorio. Incluye
búsqueda y edición de paquetes, revisión de cambios, un editor de archivos
Nix y controles para validar, probar y aplicar cambios. Revisa cada cambio
antes de aplicarlo.

Si QuickShell y `nix-search-cli` aún no están disponibles, inicia el
instalador con:

```bash
nix shell -p quickshell nix-search-cli -c ./installer/run.sh
```

De lo contrario, ejecuta:

```bash
./installer/run.sh
```

Para mostrar u ocultar el instalador mediante una combinación de teclas:

```bash
./installer/toggle.sh
```

Para forzar su cierre incluso si hay un comando en ejecución:

```bash
./installer/toggle.sh --force
```

Por defecto, el backend de Rust se compila fuera del repositorio, en
`~/.cache/nix-home-installer/target`. Puedes cambiar la ubicación de
compilación mediante `CARGO_TARGET_DIR`.

## OozeLogin (pantalla de inicio de sesión)

`modules/desktop/shell/oozelogin.nix` habilita OozeLogin, una pantalla de bienvenida de
QuickShell para greetd que cuenta con su propia ventana de ajustes.
Reemplaza a tuigreet. Encontrarás más detalles en
`modules/desktop/shell/oozelogin.nix`.

| Comando | Función |
|---|---|
| `oozelogin-settings` | Abre la ventana de ajustes (apariencia, paneles, acceso, clima y OozeShell). |
| `oozelogin-preview` | Ejecuta la pantalla de bienvenida en una ventana para probarla (contraseña de prueba: `ooze`). |
| `oozelogin-sync` | Copia los colores de OozeShell, el fondo de pantalla y el avatar a la pantalla de inicio de sesión. |

La opción `sync.enable = true` ejecuta la sincronización automáticamente
cada vez que cambian la paleta de matugen, el fondo de pantalla de awww o
el perfil de OozeShell. Tu usuario debe pertenecer al grupo `users` para
poder editar los ajustes de la pantalla de bienvenida. Prueba los cambios
con `oozelogin-preview` antes de aplicarlos.

## Estructura del repositorio

```text
.
├── flake.nix
├── flake.lock
├── configuration.nix            # hardware, modules/ y el módulo de GPU
├── hardware-configuration.nix
├── install-nix-home.sh          # Instalador interactivo
├── update-nix-home.sh           # Actualizador
├── scripts/                     # Interfaz de terminal y funciones compartidas
├── installer/                   # Interfaz de QuickShell y backend de Rust
└── modules/
    ├── default.nix              # Importa automáticamente todos los .nix
    ├── core/                    # boot, nix, red, idioma, usuario, polkit, compatibilidad
    ├── hardware/                # audio, bluetooth y gpu/ (nvidia, amdgpu)
    ├── desktop/                 # compositors/, shell/, temas, fuentes, utilidades Wayland
    ├── services/                # flatpak, energía, almacenamiento, impresión, suwayomi
    ├── virtualization/          # qemu / libvirt
    ├── gaming/                  # steam, gamemode, launchers, compatibilidad, rendimiento
    ├── development/             # herramientas, lenguajes, direnv
    └── apps/                    # aplicaciones por categoría (navegadores, audio, media/…)
```

### Cómo añadir cosas

- **Un paquete:** agrégalo a la lista `environment.systemPackages` del archivo
  de su categoría (por ejemplo `modules/apps/browsers.nix`).
- **Una categoría nueva:** crea un archivo `.nix` dentro de la carpeta que
  corresponda. `modules/default.nix` lo importa solo; no hay que tocar ningún
  listado. Recuerda `git add`, porque los flakes solo ven archivos registrados.
- **Desactivar un módulo:** renómbralo con el prefijo `_` (por ejemplo
  `_fcitx5.nix`) y deja de importarse.
- **GPU:** `modules/hardware/gpu/` no se autoimporta. Elige el módulo en
  `configuration.nix`.

## Notas importantes

- **Versión del sistema:** Mantén `system.stateVersion` en la versión utilizada cuando se
  instaló el sistema por primera vez. No lo cambies solo para actualizar
  NixOS.
- **Entorno NVIDIA:** `modules/hardware/gpu/nvidia.nix` establece variables de entorno
  relacionadas con los gráficos. Si la configuración de tu compositor
  establece esas mismas variables, asegúrate de que los valores coincidan.
- **Polkit:** Revisa `modules/core/polkit.nix`; define qué acciones privilegiadas
  de energía se pueden realizar sin contraseña.
- **Mantenimiento:** Revisa `modules/core/maintenance.nix` y asegúrate de que los
  ajustes de mantenimiento de Btrfs correspondan a tu sistema de archivos.
- **`flake.lock`:** Mantén este archivo registrado en Git cuando la
  configuración esté en un estado estable, ya que `nix flake update` puede
  introducir cambios procedentes de los proyectos originales.

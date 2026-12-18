---
title: ARGVUS Connect
description: Google Drive en el escritorio Linux, montado como una carpeta mediante FUSE, con acceso de lectura y escritura.
---

# ARGVUS Connect

ARGVUS Connect muestra tu Google Drive como una carpeta en el escritorio Linux. La carpeta se monta con FUSE3 y admite cambios: puedes abrir y copiar archivos de ella, copiar archivos nuevos, editar y sobrescribir archivos, crear carpetas, renombrar y mover archivos y carpetas, y eliminarlos. Los cambios van directamente a Google Drive. Eliminar envía el elemento a la papelera de Google Drive. No hay copia sin conexión ni sincronización en dos sentidos: los cambios hechos en otro lugar aparecen en la carpeta tras la comprobación periódica.

ARGVUS Connect es un proyecto independiente y opcional. No necesita el escritorio ARGVUS, pero funciona con él: cuando `argvus` está instalado, `argvus connect` lo inicia y sigue el tema y el idioma de ARGVUS.

```bash
argvus-connect                  # the interface chosen in ARGVUS, or the window
argvus-connect --gui            # window
argvus-connect --tui            # terminal interface
argvus-connect status
argvus connect status           # same command through the ARGVUS CLI
```

## Limitaciones

- Google Fotos no es compatible. Desde el 31 de marzo de 2025, la API de la biblioteca de Google Fotos solo da acceso a los medios creados por la propia aplicación, por lo que no se puede montar una biblioteca de fotos completa.
- Los documentos, hojas de cálculo y presentaciones de Google aparecen como archivos de enlace que se abren en el navegador (consulta la sección sobre la carpeta más abajo). Pueden renombrarse, moverse y enviarse a la papelera, pero su contenido no se puede editar desde la carpeta.
- Un programa que reescribe bytes ya enviados a Google Drive, en un archivo de más de 8 MiB escrito de forma secuencial, recibe un error de E/S.
- `fsync` no fuerza la subida. La subida se produce cuando el programa cierra el archivo.
- Los cambios de permisos y de propietario (`chmod`, `chown`) se completan, pero se ignoran, porque Google Drive no los guarda.
- Si la carpeta se desmonta mientras un archivo aún se está escribiendo, se pierden los últimos cambios de ese archivo.
- No hay acceso sin conexión a los cambios ni sincronización en dos sentidos.

## Paquetes

| Paquete | Obligatorio | Proporciona |
|---|---|---|
| `argvus-connect` | Sí | El comando `argvus-connect`, la ventana, la interfaz de terminal, el servicio en segundo plano y la entrada de escritorio. Depende de `dbus`, `fuse3`, `gtk4`, `glib2`, `hicolor-icon-theme`, `xdg-utils`, `gcc-libs` y `glibc`. No necesita el escritorio ARGVUS. |
| `argvus` | Opcional | El comando `argvus connect`, y el tema y el idioma de ARGVUS. |
| `gnome-keyring` | Opcional, recomendado | Guarda el inicio de sesión de Google. Funciona cualquier proveedor de Secret Service. |

```bash
sudo pacman -S argvus-connect
```

Cuando `argvus-connect` no está instalado, `argvus connect` se detiene y muestra el comando de instalación.

## Configurar el cliente de Google

ARGVUS Connect no incluye un cliente de Google. Cada usuario crea un cliente OAuth en un proyecto propio de Google Cloud, en **Google Auth Platform**. Los cambios en Google Auth Platform pueden tardar unos minutos en aplicarse.

1. Abre la [consola de Google Cloud](https://console.cloud.google.com/) y crea un proyecto, o selecciona uno existente en el selector de proyectos de la parte superior.
2. Activa la API de Google Drive: ve a **APIs & Services** > **Library**, busca **Google Drive API** y elige **Enable**.
3. Abre **Google Auth Platform**. Si el proyecto aún no tiene configuración, elige **Get started** y completa:
   - **App information**: un nombre para la aplicación (por ejemplo, "ARGVUS Connect") y tu correo de soporte;
   - **Audience**: **External**;
   - **Contact information**: tu correo electrónico.

   Acepta la política de datos de usuario y elige **Create**.
4. Ve a **Data Access** > **Add or remove scopes**, añade `https://www.googleapis.com/auth/drive` (aparece como Google Drive API, `.../auth/drive`) y luego elige **Update** y **Save**. Es un ámbito restringido. Da a ARGVUS Connect acceso de lectura y escritura a los archivos de tu Google Drive. Si la lista ya incluye `https://www.googleapis.com/auth/drive.readonly`, puedes dejarlo; el ámbito completo es el que permite los cambios.
5. Elige en **Audience** cómo se publica la aplicación. Hay dos opciones:
   - **Testing** (la predeterminada): en **Test users**, elige **Add users** y añade la cuenta de Google exacta con la que vas a iniciar sesión. Solo pueden iniciar sesión las cuentas incluidas en la lista. Google caduca el inicio de sesión de las aplicaciones en Testing a los 7 días, así que tendrás que volver a iniciar sesión cada semana.
   - **In production**: elige **Publish app**. No hacen falta usuarios de prueba y el inicio de sesión no caduca cada semana. Como Google no ha verificado la aplicación, el navegador muestra «Google hasn't verified this app»: elige **Advanced**, entra en la aplicación y permite el acceso. La verificación no es necesaria para uso propio.
6. Ve a **Clients** > **Create client**, elige como **Application type** **Desktop app**, escribe cualquier nombre y elige **Create**. Descarga el archivo JSON del cliente con el botón de descarga del cuadro de diálogo o más tarde desde la lista de clientes.
7. Entrega el cliente a ARGVUS Connect de una de estas formas:

```bash
argvus-connect configure --credentials-file ~/Downloads/client_secret_….json
argvus-connect configure --client-id YOUR_CLIENT_ID --client-secret YOUR_CLIENT_SECRET
```

En la ventana, usa **Configurar cliente de Google** y después **Importar archivo del cliente**, o pega el ID y el secreto del cliente. Cambiar de cliente cierra la sesión, porque un inicio de sesión pertenece al cliente que lo emitió. Después, inicia sesión con `argvus-connect login`, como se describe en la siguiente sección.

## Iniciar sesión y montar

```bash
argvus-connect login
```

El comando muestra la dirección de inicio de sesión y la abre en el navegador cuando hay una pantalla disponible. El inicio de sesión termina en una página servida en `127.0.0.1`. El comando espera el resultado. Un inicio de sesión que no termina por sí solo se detiene tras cinco minutos.

Tras un inicio de sesión correcto, Google Drive se monta en `~/Google Drive` si `mount.automount` está activado, que es el valor predeterminado. También puedes montar y desmontar manualmente:

```bash
argvus-connect mount
argvus-connect unmount
```

Las cuentas que iniciaron sesión antes de admitir escritura solo tienen acceso de lectura. La carpeta sigue siendo de solo lectura, y la fila **Acceso** muestra **Solo lectura** con una segunda línea «Vuelve a iniciar sesión y permite cambiar tus archivos» (`argvus-connect status` imprime esa línea debajo del valor). La ventana y la interfaz de terminal ofrecen de nuevo **Iniciar sesión**. Añade el ámbito `https://www.googleapis.com/auth/drive` en **Data Access** (paso 4 de arriba) e inicia sesión de nuevo para activar la escritura.

Si vuelves a iniciar sesión con la **misma** cuenta (por ejemplo, para permitir cambios), se conservan la lista de archivos y la caché. La carpeta se vuelve a montar con el nuevo permiso si estaba montada antes o si `mount.automount` está activado, que es el valor predeterminado. Iniciar sesión con **otra** cuenta reemplaza todo.

## La carpeta

- El punto de montaje predeterminado es `~/Google Drive`. Usa `mount.path` en la configuración para elegir otra ruta absoluta. La carpeta se crea si no existe. Se rechaza un directorio que no está vacío, porque los archivos que hubiera debajo quedarían ocultos.
- Los documentos, hojas de cálculo, presentaciones y otros archivos nativos de Google aparecen como archivos de enlace `.desktop`, por ejemplo `Plan.desktop`. Al abrir uno, el documento se abre en el navegador. Los archivos nativos sin enlace web y los archivos en la papelera no se muestran.
- Un `/` en el nombre de un archivo se muestra como `／` (barra de ancho completo). Cuando dos entradas de una misma carpeta tienen el mismo nombre, la segunda recibe un número: `informe (2).pdf`, o `Fotos (2)` para una carpeta o para un nombre sin extensión. Los números se mantienen entre reinicios.
- Los cambios en Google Drive se comprueban cada 60 segundos de forma predeterminada. **Buscar cambios** en la ventana o en la interfaz de terminal, o `argvus-connect sync`, comprueba ahora.

### Escribir en la carpeta

- Puedes crear carpetas, copiar archivos nuevos en la carpeta, sobrescribir o editar archivos existentes, renombrar y mover archivos y carpetas (también entre carpetas), y eliminar archivos y carpetas vacías.
- Eliminar envía el elemento a la **papelera de Google Drive**, desde donde puede recuperarse. Renombrar un archivo sobre otro existente mueve el archivo reemplazado a la papelera.
- Una carpeta que no está vacía no se puede eliminar. El programa recibe `Directory not empty`; vacía primero la carpeta.
- Las subidas no se guardan como copia local. Un archivo que se escribe de principio a fin (por ejemplo con `cp`, `rsync` o un gestor de archivos) se envía a Google Drive en partes de 8 MiB mientras se escribe, usando solo memoria; los archivos de hasta 8 MiB permanecen en memoria hasta que se cierran. Solo cuando un programa escribe fuera de orden o edita un archivo existente en su lugar, el contenido se guarda en un archivo temporal anónimo, en `~/.cache/argvus/connect/uploads`, hasta que termina la subida. El archivo no tiene nombre y se elimina automáticamente, incluso tras un fallo.
- La subida termina cuando el programa cierra el archivo. Los errores se notifican al programa al cerrarlo: si el almacenamiento de Google Drive está lleno aparece `No space left on device`, y si se pierde el permiso aparece `Permission denied`.
- El espacio libre que muestran `df` y los gestores de archivos es la cuota de almacenamiento de Google Drive.
- Si Google Drive rechaza un cambio, el estado muestra el problema «Un cambio en la carpeta no llegó a Google Drive: …», con el motivo.

## Interfaces

| Comando | Resultado |
|---|---|
| `argvus-connect` | Abre la interfaz elegida en ARGVUS (consulta la sección siguiente). Sin esa elección, abre la ventana GTK cuando hay una pantalla disponible, y la interfaz de terminal en caso contrario. |
| `argvus-connect --gui` | Abre la ventana GTK. La ventana se abre a `1380 × 840`, el tamaño del Centro de Control de ARGVUS; en ARGVUS flota, centrada en la pantalla. |
| `argvus-connect --tui` | Abre la interfaz de terminal. Si se inicia fuera de un terminal, abre uno mediante `argvus tui-terminal` cuando ARGVUS está instalado. |
| `argvus-connect status [--json]` | Muestra la cuenta, el montaje, el acceso, las actualizaciones y la caché. `--json` imprime el estado en JSON. |
| `argvus-connect configure` | Define el cliente de Google (`--client-id` con `--client-secret`, o `--credentials-file`). |
| `argvus-connect login` | Inicia sesión en Google Drive y espera el resultado. |
| `argvus-connect logout` | Cierra la sesión. |
| `argvus-connect mount`, `unmount` | Monta o desmonta la carpeta. |
| `argvus-connect sync` | Comprueba ahora si hay cambios en Google Drive. |
| `argvus-connect clear-cache` | Elimina los bloques de archivos descargados. |

`--gui` y `--tui` no se pueden combinar. Los mismos comandos están disponibles como `argvus connect`, con los mismos argumentos, por ejemplo `argvus connect --tui` o `argvus connect sync`.

Solo se ejecuta una ventana de ARGVUS Connect a la vez. `argvus-connect --gui` enfoca la ventana que ya está abierta en lugar de abrir otra: en Hyprland la ventana pasa al frente y Hyprland cambia al espacio de trabajo donde está. Fuera de Hyprland, un segundo inicio se entrega a la ventana en ejecución. `--tui` iniciado fuera de una terminal, por ejemplo desde un menú o un atajo de teclado, enfoca la ventana de terminal abierta de ARGVUS Connect; si no existe, abre una nueva, y un archivo de bloqueo `argvus-connect-tui.lock` en `$XDG_RUNTIME_DIR` impide que dos inicios rápidos abran dos ventanas. Fuera de Hyprland no se detecta una ventana de terminal abierta, así que un inicio posterior abre otra. `--tui` iniciado dentro de una terminal se ejecuta en esa terminal y no se comprueba.

La ventana y la interfaz de terminal muestran el mismo estado y ofrecen las mismas acciones. El estado incluye una fila **Acceso** con el valor «Lectura y escritura» o «Solo lectura». Un inicio de sesión de solo lectura que necesita un nuevo inicio muestra «Solo lectura» con la segunda línea «Vuelve a iniciar sesión y permite cambiar tus archivos».

### Elegir la interfaz

Sin `--gui` ni `--tui`, `argvus-connect` (y `argvus connect`) abre la interfaz elegida en ARGVUS Control Center > Appearance > Application Style > Application Interfaces > ARGVUS Connect. La elección se guarda como `gui` o `tui` en `/appearance/application_interfaces/connect`, y el valor predeterminado es la ventana. En el modo de ventana flotante de ARGVUS la ventana siempre se abre, porque ese modo no permite aplicaciones de terminal. Sin pantalla se abre la interfaz de terminal. Sin ARGVUS instalado, la ventana se abre cuando hay una pantalla. `--gui` y `--tui` siempre tienen prioridad sobre la elección.

### Diseño

La ventana y la interfaz de terminal usan el mismo diseño:

Debajo del encabezado, un titular resume el estado.
A la izquierda, la sección **Conexión** (Cuenta, Carpeta, Acceso) y la sección **Actividad y caché** (Actualizaciones, y Caché con una barra de uso).
A la derecha, la sección **Acciones**, una cuadrícula de tarjetas. La primera acción ocupa todo el ancho y las demás se muestran de dos en dos.
Debajo, la sección **Configuración** (Iniciar con la sesión, Configurar cliente de Google) y **Cerrar sesión** por separado, en rojo.

Las cuatro teclas de flecha mueven entre las tarjetas; la interfaz de terminal también acepta `h`, `j`, `k` y `l`. Enter ejecuta la tarjeta elegida, F5 actualiza y Esc cierra. Las terminales estrechas muestran el estado encima de las acciones. Las terminales cortas ocultan las descripciones de las tarjetas y se desplazan para mantener visible la tarjeta elegida.

## Iniciar con la sesión

La ventana y la interfaz de terminal ofrecen **Iniciar con la sesión**, que activa la unidad de usuario de systemd `argvus-connect.service`. Con ella activa, la carpeta se monta al iniciar sesión. **No iniciar con la sesión** desactiva la unidad. Sin ella, el servicio en segundo plano arranca cuando una interfaz o un comando lo necesita.

## Cerrar sesión, desmontar y caché

- **Cerrar sesión** desmonta la carpeta, elimina el inicio de sesión guardado en el llavero y borra la caché y la copia del índice. ARGVUS Connect no pide a Google que revoque la autorización.
- **Desmontar** quita la carpeta del gestor de archivos. Los archivos siguen en Google Drive. Si un archivo de la carpeta está abierto, la carpeta se desvincula de inmediato y el archivo abierto sigue leyéndose hasta que se cierra. Si la carpeta sigue montada, el desmontaje indica que hay archivos abiertos: ciérralos y vuelve a desmontar. Un archivo que aún se está escribiendo pierde sus últimos cambios al desmontar.
- **Vaciar caché** elimina las copias descargadas. Se descargan de nuevo cuando se abren.

La caché y la copia del índice se guardan en `$XDG_CACHE_HOME/argvus/connect` (predeterminado `~/.cache/argvus/connect`). La caché guarda hasta `cache.limit_mib` MiB de bloques de archivos. Las subidas en curso que necesitan un archivo temporal se guardan en la subcarpeta `uploads` de ese mismo directorio.

## Configuración

El archivo de configuración es `$XDG_CONFIG_HOME/argvus/connect/config.toml` (predeterminado `~/.config/argvus/connect/config.toml`). Es privado (modo 0600) porque contiene tu cliente de OAuth. El servicio en segundo plano es quien lo escribe; la ventana, la interfaz de terminal y la línea de comandos cambian la configuración a través del servicio.

```toml
version = 1

[google]
client_id = "YOUR_CLIENT_ID.apps.googleusercontent.com"
client_secret = "YOUR_CLIENT_SECRET"

[mount]
# path = "/home/you/Google Drive"   # empty: ~/Google Drive
automount = true
read_only = false

[cache]
limit_mib = 2048

[sync]
poll_interval_seconds = 60
```

| Clave | Predeterminado | Significado |
|---|---|---|
| `google.client_id`, `google.client_secret` | vacío | Tu cliente de OAuth (Aplicación de escritorio). |
| `mount.path` | `~/Google Drive` | Punto de montaje. Debe ser una ruta absoluta. |
| `mount.automount` | `true` | Monta la unidad cuando el servicio arranca con una cuenta con sesión iniciada. |
| `mount.read_only` | `false` | `true` mantiene la carpeta de solo lectura, incluso si la cuenta tiene permiso de escritura. |
| `cache.limit_mib` | `2048` | Espacio en disco para los bloques de archivos descargados, en MiB. El mínimo es 64. |
| `sync.poll_interval_seconds` | `60` | Segundos entre comprobaciones de cambios remotos. El mínimo es 15. |

El token de actualización no está en este archivo. Se guarda en el llavero de Secret Service, por ejemplo GNOME Keyring.

## Solución de problemas

- **"ARGVUS Connect has not completed the Google verification process. The app is currently being tested, and can only be accessed by developer-approved testers."** (Error 403: access_denied). La cuenta de Google elegida en el navegador no es un usuario de prueba. Añádela en **Audience** > **Test users**, o publica la aplicación, y luego ejecuta `argvus-connect login` de nuevo.
- **Sesión cerrada cada semana.** La aplicación está en estado **Testing** (Prueba), y Google caduca el inicio de sesión a los 7 días. Vuelve a iniciar sesión con `argvus-connect login`, o publica la aplicación (**Audience** > **Publish app**).
- **«Google hasn't verified this app» (Google no ha verificado esta aplicación).** Es lo esperado para una aplicación que creaste tú, también en producción. Elige **Advanced** y continúa para uso propio.
- **Escribir falla con «Read-only file system».** La cuenta se conectó solo con permiso de lectura, o `mount.read_only` vale `true`. Vuelve a iniciar sesión con `argvus-connect login` y permite cambiar tus archivos, o define `read_only = false` en la sección `[mount]`. `argvus-connect status` muestra la fila Acceso.
- **La carpeta aparece vacía en todos los programas** (Nautilus, yazi, superfile, `ls`). El servicio no está montado. Normalmente no está configurado (el estado dice «No hay ningún cliente de Google configurado», o falta `~/.config/argvus/connect/config.toml`) o no has iniciado sesión. Ejecuta `argvus-connect status`. Configura el cliente con `argvus-connect configure --credentials-file <archivo>` y luego ejecuta `argvus-connect login`. Los gestores de archivos de terminal como yazi y superfile funcionan con la carpeta como con cualquier otro directorio.
- **«No space left on device» al copiar o guardar.** El almacenamiento de Google Drive está lleno. Libera espacio en Google Drive o vacía la papelera, y luego copia el archivo de nuevo.
- **«Permission denied» al escribir.** El inicio de sesión ya no permite cambios. Ejecuta `argvus-connect login` de nuevo.
- **Google muestra una casilla por cada permiso durante el inicio de sesión.** Marca el permiso que permite a ARGVUS Connect ver, editar, crear y eliminar tus archivos de Google Drive. Si no, **Acceso** sigue en **Solo lectura**. Ejecuta `argvus-connect login` de nuevo después de marcarlo.
- **«A change in the folder did not reach Google Drive: …» (un cambio en la carpeta no llegó a Google Drive).** Google Drive rechazó un cambio hecho en la carpeta. El mensaje indica el motivo. Corrígelo y haz el cambio de nuevo.
- **«Directory not empty» al eliminar una carpeta.** Solo se pueden eliminar carpetas vacías. Elimina primero los archivos que contienen.
- **«Files … are still open» (siguen abiertos archivos en …), o «Device or resource busy» al desmontar.** Un programa está usando un archivo de la carpeta. Ciérralo y vuelve a desmontar.
- **«is not empty» al montar.** El punto de montaje ya tiene archivos. Mueve o vacía esa carpeta, o define `mount.path` con otro directorio.
- **«Google Drive cannot be reached» (no se puede acceder a Google Drive).** Comprueba la conexión de red y luego ejecuta `argvus-connect sync`.
- **«The cache cannot be used» (la caché no se puede usar).** Ejecuta `argvus-connect clear-cache`. Si persiste, comprueba el espacio libre en `$XDG_CACHE_HOME/argvus/connect`.
- **Registros del servicio.** Ejecuta `journalctl --user -u argvus-connect.service`.

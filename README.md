# Mi NixOS

> Una configuración modular para **NixOS** acompañada por **Nixia**, un asistente local capaz de administrar el escritorio mediante lenguaje natural.

![Estado](https://img.shields.io/badge/Estado-En%20desarrollo-blue)
![Licencia](https://img.shields.io/badge/Licencia-MIT-green)

---

# ¿Qué es Mi NixOS?

**Mi NixOS no es una distribución Linux.**

Es un proyecto construido sobre **NixOS** cuyo objetivo es proporcionar una configuración moderna, modular y completamente declarativa.

Su propósito es permitir que cualquier usuario pueda construir un escritorio reproducible, mantenible y fácil de personalizar sin perder las ventajas del modelo declarativo de NixOS.

El proyecto incorpora un asistente llamado **Nixia**, diseñado específicamente para administrar esta configuración mediante lenguaje natural.

---

# Objetivos del proyecto

Mi NixOS busca demostrar que un sistema Linux puede administrarse mediante lenguaje natural sin perder transparencia ni control.

Los principios del proyecto son:

- Configuración declarativa.
- Cambios explicables.
- Validación automática.
- Reversibilidad.
- Funcionamiento completamente local.
- Modularidad.
- Facilidad de mantenimiento.

---

# ¿Qué es Nixia?

Nixia es un asistente local especializado en Mi NixOS.

No es un chatbot de propósito general.

No pretende sustituir el conocimiento del usuario ni ocultar el funcionamiento interno de NixOS.

Su objetivo es interpretar solicitudes escritas en lenguaje natural y convertirlas en cambios declarativos verificables.

Actualmente Nixia puede:

- Analizar solicitudes.
- Localizar parámetros configurables.
- Generar propuestas de cambio.
- Solicitar confirmación.
- Validar mediante `nixos-rebuild test`.
- Aplicar cambios con `nixos-rebuild switch`.
- Restaurar automáticamente la configuración anterior cuando ocurre un error.

Toda la información se procesa **localmente**.

Nixia **no envía información personal a Internet**.

---

# ¿A quién está dirigido?

Mi NixOS está pensado para usuarios que ya poseen conocimientos básicos de Linux y desean aprender o utilizar NixOS con una configuración moderna.

No pretende sustituir la documentación oficial de NixOS.

Comprender los fundamentos del sistema facilitará enormemente el uso y la personalización del proyecto.

---

# Requisitos

## Opción recomendada

Se recomienda instalar **NixOS utilizando el instalador gráfico oficial**.

Es la forma más sencilla de comenzar y garantiza una instalación base completamente funcional.

---

## Usuarios avanzados

Si ya conoces NixOS puedes utilizar una instalación mínima.

Mi NixOS utiliza:

- Flakes
- Home Manager
- Wayland
- MangoWM

---

# Instalación

## Paso 1. Instalar NixOS

Realiza una instalación normal utilizando el instalador gráfico.

Cuando finalice:

```bash
sudo reboot
```

---

## Paso 2. Instalar Git

Si Git no está instalado:

```bash
nix-shell -p git
```

o instálalo mediante tu configuración habitual.

---

## Paso 3. Clonar el proyecto

```bash
git clone https://github.com/TU-USUARIO/mi-nixos.git

cd mi-nixos
```

---

## Paso 4. Ejecutar el instalador

El proyecto incluye un asistente que prepara automáticamente la configuración del equipo.

```bash
chmod +x setup.sh

./setup.sh
```

Durante la ejecución solicitará:

- Nombre de usuario.
- Nombre completo.
- Hostname.
- Zona horaria.
- Idioma.
- Distribución del teclado.

Después:

- Detectará el hardware.
- Copiará `hardware-configuration.nix`.
- Generará la configuración local.
- Preparará el proyecto para ese equipo.

No será necesario modificar archivos manualmente.

---

## Paso 5. Probar la configuración

Antes de aplicar cambios permanentes ejecuta:

```bash
sudo nixos-rebuild test --flake .#HOSTNAME
```

Este comando verifica que toda la configuración sea válida sin modificar permanentemente el sistema.

Si aparece algún error, corrígelo antes de continuar.

---

## Paso 6. Aplicar la configuración

Si la prueba termina correctamente:

```bash
sudo nixos-rebuild switch --flake .#HOSTNAME
```

Cuando termine:

```bash
sudo reboot
```

---

# Primer inicio

Después del reinicio aparecerá el escritorio configurado por Mi NixOS.

A partir de este momento podrás iniciar **Nixia** desde Walker.

---

# Primeras pruebas

Ejemplos de solicitudes:

```
Pon Waybar transparente en 0.40
```

```
Pon la opacidad de las ventanas en 0.90
```

```
Desactiva las animaciones
```

```
Cambia el wallpaper a /home/usuario/Pictures/fondo.jpg
```

Antes de modificar cualquier archivo, Nixia mostrará una propuesta para que el usuario decida si desea continuar.

---

# ¿Cómo funciona?

```
Usuario
    │
    ▼
Nixia interpreta la solicitud
    │
    ▼
Busca el parámetro correspondiente
    │
    ▼
Genera una propuesta
    │
    ▼
Solicita confirmación
    │
    ▼
Valida con nixos-rebuild test
    │
    ▼
Aplica el cambio
```

---

# Arquitectura

```
mi-nixos/
├── core/
├── docs/
├── modules/
├── packages/
├── profiles/
├── settings/
├── nixia/
│   ├── app/
│   ├── gui/
│   ├── prompts/
│   ├── knowledge/
│   └── schema/
├── configuration.nix
├── home.nix
├── flake.nix
└── setup.sh
```

---

# Esquemas

Los parámetros editables por Nixia se describen mediante archivos TOML ubicados en:

```
nixia/schema/
```

Cada parámetro define:

- Archivo donde se encuentra.
- Nombre de la clave.
- Tipo de dato.
- Alias reconocidos.
- Límites permitidos.
- Valor por defecto.

Gracias a este sistema es posible ampliar las capacidades de Nixia sin modificar el motor principal.

---

# Seguridad

Nixia:

- Trabaja únicamente dentro del proyecto.
- Nunca modifica archivos sin mostrar previamente una propuesta.
- Solicita confirmación antes de aplicar cualquier cambio.
- Valida la configuración antes de hacerla permanente.
- Restaura automáticamente la configuración anterior si la validación falla.
- Funciona completamente de forma local.

---

# Problemas frecuentes

## No existe `hardware-configuration.nix`

Ejecuta nuevamente:

```bash
./setup.sh
```

---

## La interfaz gráfica no abre

Verifica que el proyecto haya sido inicializado mediante `setup.sh`.

---

## No aparece la ventana para introducir la contraseña

Comprueba que exista un agente Polkit en ejecución.

---

## `nixos-rebuild` falla

Ejecuta:

```bash
sudo nixos-rebuild test --flake .#HOSTNAME
```

y revisa cuidadosamente el mensaje mostrado por NixOS.

---

# Hoja de ruta

Las siguientes versiones incorporarán nuevas capacidades a Nixia, entre ellas:

- Administración de temas GTK.
- Iconos.
- Cursores.
- Configuración de Ghostty.
- Fuentes.
- Monitores.
- Bluetooth.
- Perfiles completos de escritorio.
- Mejor comprensión del lenguaje natural.

---

# Estado del proyecto

Mi NixOS es un proyecto en evolución.

El objetivo es convertir a Nixia en un asistente capaz de administrar un escritorio NixOS completo mediante lenguaje natural, manteniendo siempre una configuración declarativa, reproducible y fácil de mantener.

---

# Descargo de responsabilidad

Este proyecto se distribuye con fines educativos, de investigación y uso personal.

Aunque Mi NixOS y Nixia realizan validaciones antes de aplicar cualquier cambio, no es posible garantizar la compatibilidad con todos los equipos, controladores o escenarios de uso.

El usuario es responsable de revisar las propuestas generadas por Nixia antes de aceptarlas y de mantener copias de seguridad de su información cuando utilice el proyecto en sistemas importantes o de producción.

Los autores y colaboradores no serán responsables por pérdidas de información, interrupciones del servicio, daños al hardware o cualquier otra consecuencia derivada del uso de este software.

---

# Contribuciones

Las contribuciones son bienvenidas.

Si encuentras un problema o deseas proponer una mejora, abre un **Issue** o envía un **Pull Request**.

---

# Licencia

MIT

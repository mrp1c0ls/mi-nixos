# Mi NixOS

Configuración modular de NixOS con un agente local llamado **Nixia**, diseñado para administrar el sistema mediante lenguaje natural.

## Estado

Versión actual: `0.1.0`

Nixia ya puede:

* leer archivos del proyecto;
* buscar configuraciones;
* responder preguntas usando un modelo local;
* proponer cambios;
* modificar valores declarativos;
* validar con `nixos-rebuild test`;
* aplicar con `nixos-rebuild switch`;
* restaurar el archivo original si la validación falla.

## Estructura

```text
mi-nixos/
├── core/
├── modules/
├── packages/
├── profiles/
├── settings/
├── nixia/
│   ├── app/
│   ├── knowledge/
│   ├── prompts/
│   └── schema/
├── docs/
├── configuration.nix
├── flake.nix
└── home.nix
```

## Nixia

Nixia es un agente local especializado en administrar Mi NixOS.

No es un chatbot general.

Su función principal es traducir peticiones del usuario en cambios declarativos, mostrar la modificación, pedir confirmación, validar y aplicar.

## Requisitos actuales

* NixOS con flakes
* Home Manager
* Rust y Cargo
* Ollama
* Modelo local `qwen2.5-coder:3b`

## Compilar Nixia

```bash
cd ~/Proyectos/mi-nixos/nixia/app

cargo fmt
cargo clippy
cargo build
```

El ejecutable se genera en:

```text
nixia/app/target/debug/nixia
```

## Comandos

### Estado

```bash
nixia status
```

### Listar archivos

```bash
nixia list settings
```

### Leer un archivo

```bash
nixia read settings/appearance.nix
```

### Buscar texto

```bash
nixia search opacity
```

### Consultar a Nixia

```bash
nixia ask "¿Dónde se configura la transparencia?"
```

### Mostrar una propuesta

```bash
nixia propose "Pon el radio de bordes en 8"
```

### Aplicar un cambio

```bash
nixia apply "Desactiva las animaciones"
```

Nixia:

1. encuentra el parámetro;
2. muestra el cambio;
3. solicita confirmación;
4. crea un respaldo temporal;
5. modifica el archivo;
6. ejecuta `nixos-rebuild test`;
7. ejecuta `nixos-rebuild switch`;
8. restaura el archivo anterior si algo falla;
9. elimina el respaldo si todo termina correctamente.

## Tipos soportados

Actualmente el Schema Engine soporta:

* `float`
* `boolean`
* `integer`
* `string`

## Esquemas

Los parámetros editables se definen en:

```text
nixia/schema/
```

Ejemplo:

```toml
[borderRadius]
file = "settings/appearance.nix"
key = "borderRadius"
type = "integer"
description = "Radio de las esquinas de las ventanas."

aliases = [
  "radio de bordes",
  "bordes redondeados",
  "esquinas"
]

minimum = 0
maximum = 30
default = 4
step = 1
```

Esto permite agregar opciones nuevas sin escribir reglas específicas para cada parámetro.

## Ejemplos

```bash
nixia apply "Pon la opacidad de ventanas desenfocadas en 0.90"
```

```bash
nixia apply "Desactiva las animaciones"
```

```bash
nixia apply "Pon el radio de bordes en 6"
```

```bash
nixia apply "Cambia el teclado a latam"
```

## Seguridad

Nixia:

* solo trabaja dentro del proyecto;
* no modifica archivos sin confirmación;
* no navega por Internet;
* valida antes de dejar un cambio permanente;
* restaura el archivo anterior si falla la validación;
* utiliza un modelo ejecutado localmente.

## Filosofía

Mi NixOS prioriza:

* simplicidad;
* configuración declarativa;
* cambios explicables;
* validación automática;
* reversibilidad;
* mantenimiento sencillo.

## Licencia

MIT

#!/usr/bin/env bash

set -euo pipefail

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SETTINGS_DIR="$PROJECT_ROOT/settings"
LOCAL_FILE="$SETTINGS_DIR/local.nix"
HARDWARE_FILE="$PROJECT_ROOT/hardware-configuration.nix"

echo
echo "======================================"
echo "          NIXIA SETUP"
echo "======================================"
echo

default_user="${SUDO_USER:-${USER:-user}}"
default_hostname="$(hostname)"
default_full_name="$default_user"
default_timezone="$(timedatectl show --property=Timezone --value 2>/dev/null || true)"
default_timezone="${default_timezone:-America/Mexico_City}"

read -r -p "Usuario [$default_user]: " username
username="${username:-$default_user}"

read -r -p "Nombre completo [$default_full_name]: " full_name
full_name="${full_name:-$default_full_name}"

read -r -p "Hostname [$default_hostname]: " hostname_value
hostname_value="${hostname_value:-$default_hostname}"

read -r -p "Zona horaria [$default_timezone]: " timezone
timezone="${timezone:-$default_timezone}"

read -r -p "Locale [es_MX.UTF-8]: " locale
locale="${locale:-es_MX.UTF-8}"

read -r -p "Mapa de consola [la-latin1]: " console_keymap
console_keymap="${console_keymap:-la-latin1}"

read -r -p "Distribución de teclado [latam]: " keyboard_layout
keyboard_layout="${keyboard_layout:-latam}"

echo
echo "Detectando hardware gráfico..."

gpu_info="$(lspci 2>/dev/null | grep -Ei 'VGA|3D|Display' || true)"
hardware_profile="generic"
is_laptop="false"

if [[ -d /sys/class/power_supply/BAT0 || -d /sys/class/power_supply/BAT1 ]]; then
  is_laptop="true"
fi

if grep -qi "NVIDIA" <<< "$gpu_info" && grep -Eqi "Intel|AMD|ATI" <<< "$gpu_info"; then
  hardware_profile="nvidia-hybrid"
elif grep -qi "NVIDIA" <<< "$gpu_info"; then
  echo "NVIDIA dedicada detectada. Se usará perfil genérico por ahora."
elif grep -Eqi "AMD|ATI" <<< "$gpu_info"; then
  echo "GPU AMD detectada. Se usará perfil genérico."
elif grep -qi "Intel" <<< "$gpu_info"; then
  echo "GPU Intel detectada. Se usará perfil genérico."
else
  echo "No se detectó una GPU conocida. Se usará perfil genérico."
fi

mkdir -p "$SETTINGS_DIR"

cat > "$LOCAL_FILE" <<LOCAL_EOF
{
  username = "$username";
  fullName = "$full_name";
  hostname = "$hostname_value";

  flakePath = "$PROJECT_ROOT";

  timezone = "$timezone";
  locale = "$locale";
  consoleKeyMap = "$console_keymap";
  keyboardLayout = "$keyboard_layout";
}
LOCAL_EOF

cat > "$SETTINGS_DIR/hardware.nix" <<HARDWARE_EOF
{
  profile = "$hardware_profile";
  laptop = $is_laptop;
  bluetooth = true;
}
HARDWARE_EOF

if [[ -f /etc/nixos/hardware-configuration.nix ]]; then
  cp /etc/nixos/hardware-configuration.nix "$HARDWARE_FILE"
  echo "✓ hardware-configuration.nix copiado desde /etc/nixos"
else
  echo
  echo "No se encontró /etc/nixos/hardware-configuration.nix."
  echo "Generándolo con nixos-generate-config..."
  sudo nixos-generate-config --show-hardware-config > "$HARDWARE_FILE"
  echo "✓ hardware-configuration.nix generado"
fi

echo
echo "Configuración creada:"
echo "  Usuario:    $username"
echo "  Hostname:   $hostname_value"
echo "  Zona:       $timezone"
echo "  Teclado:    $keyboard_layout"
echo "  Hardware:   $hardware_profile"
echo "  Laptop:     $is_laptop"
echo
echo "Siguiente paso:"
echo
echo "  sudo nixos-rebuild test --flake \"$PROJECT_ROOT#$hostname_value\""
echo
echo "Si la prueba termina correctamente:"
echo
echo "  sudo nixos-rebuild switch --flake \"$PROJECT_ROOT#$hostname_value\""
echo

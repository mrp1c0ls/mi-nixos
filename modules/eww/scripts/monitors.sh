#!/usr/bin/env bash

set -u

LAPTOP="eDP-1"
HDMI="HDMI-A-4"

LAPTOP_MODE="1920x1080@60.052Hz"
HDMI_MODE_60="1920x1080@60Hz"
HDMI_MODE_75="1920x1080@75.001Hz"

notify() {
  notify-send \
    --app-name="Centro de monitores" \
    --icon=video-display \
    "Monitores" \
    "$1"
}

stop_kanshi() {
  systemctl --user stop kanshi.service >/dev/null 2>&1 || true
}

start_kanshi() {
  systemctl --user restart kanshi.service
  notify "Configuración automática activada"
}

hdmi_connected() {
  wlr-randr 2>/dev/null | grep -q "^${HDMI} "
}

require_hdmi() {
  if ! hdmi_connected; then
    notify "No se detectó ningún monitor HDMI"
    exit 1
  fi
}

layout_left() {
  require_hdmi
  stop_kanshi

  wlr-randr \
    --output "$HDMI" \
      --on \
      --mode "$HDMI_MODE_75" \
      --pos 0,0 \
    --output "$LAPTOP" \
      --on \
      --mode "$LAPTOP_MODE" \
      --pos 1920,0

  notify "Monitor HDMI colocado a la izquierda"
}

layout_right() {
  require_hdmi
  stop_kanshi

  wlr-randr \
    --output "$LAPTOP" \
      --on \
      --mode "$LAPTOP_MODE" \
      --pos 0,0 \
    --output "$HDMI" \
      --on \
      --mode "$HDMI_MODE_75" \
      --pos 1920,0

  notify "Monitor HDMI colocado a la derecha"
}

laptop_only() {
  stop_kanshi

  wlr-randr \
    --output "$LAPTOP" \
      --on \
      --mode "$LAPTOP_MODE" \
      --pos 0,0 \
    --output "$HDMI" \
      --off 2>/dev/null || true

  notify "Usando solamente la pantalla de la laptop"
}

hdmi_only() {
  require_hdmi
  stop_kanshi

  wlr-randr \
    --output "$HDMI" \
      --on \
      --mode "$HDMI_MODE_75" \
      --pos 0,0 \
    --output "$LAPTOP" \
      --off

  notify "Usando solamente el monitor HDMI"
}

set_hdmi_60() {
  require_hdmi
  stop_kanshi

  wlr-randr \
    --output "$HDMI" \
    --mode "$HDMI_MODE_60"

  notify "Monitor HDMI configurado a 60 Hz"
}

set_hdmi_75() {
  require_hdmi
  stop_kanshi

  wlr-randr \
    --output "$HDMI" \
    --mode "$HDMI_MODE_75"

  notify "Monitor HDMI configurado a 75 Hz"
}

status() {
  local kanshi_status="Manual"
  local laptop_enabled="no"
  local hdmi_enabled="no"
  local laptop_position=""
  local hdmi_position=""
  local hdmi_frequency=""

  if systemctl --user is-active --quiet kanshi.service; then
    kanshi_status="Automático"
  fi

  if wlr-randr 2>/dev/null | awk '
    /^eDP-1 / { found=1; next }
    /^[^ ]/ && found { exit }
    found && /Enabled: yes/ { enabled=1 }
    END { exit !enabled }
  '; then
    laptop_enabled="yes"
  fi

  if wlr-randr 2>/dev/null | awk '
    /^HDMI-A-4 / { found=1; next }
    /^[^ ]/ && found { exit }
    found && /Enabled: yes/ { enabled=1 }
    END { exit !enabled }
  '; then
    hdmi_enabled="yes"
  fi

  laptop_position="$(
    wlr-randr 2>/dev/null |
      awk '
        /^eDP-1 / { found=1; next }
        /^[^ ]/ && found { exit }
        found && /Position:/ { print $2; exit }
      '
  )"

  hdmi_position="$(
    wlr-randr 2>/dev/null |
      awk '
        /^HDMI-A-4 / { found=1; next }
        /^[^ ]/ && found { exit }
        found && /Position:/ { print $2; exit }
      '
  )"

  hdmi_frequency="$(
    wlr-randr 2>/dev/null |
      awk '
        /^HDMI-A-4 / { found=1; next }
        /^[^ ]/ && found { exit }
        found && /current/ {
          for (i=1; i<=NF; i++) {
            if ($i == "Hz") {
              print $(i-1)
              exit
            }
          }
        }
      '
  )"

  if [[ "$laptop_enabled" == "yes" && "$hdmi_enabled" == "yes" ]]; then
    if [[ "$hdmi_position" == "0,0" ]]; then
      printf '%s · HDMI izquierda · %s Hz\n' \
        "$kanshi_status" "${hdmi_frequency:-?}"
    else
      printf '%s · HDMI derecha · %s Hz\n' \
        "$kanshi_status" "${hdmi_frequency:-?}"
    fi
  elif [[ "$laptop_enabled" == "yes" ]]; then
    printf '%s · Solo laptop\n' "$kanshi_status"
  elif [[ "$hdmi_enabled" == "yes" ]]; then
    printf '%s · Solo HDMI · %s Hz\n' \
      "$kanshi_status" "${hdmi_frequency:-?}"
  else
    printf '%s · Sin pantallas activas\n' "$kanshi_status"
  fi
}

case "${1:-status}" in
  left)
    layout_left
    ;;

  right)
    layout_right
    ;;

  laptop)
    laptop_only
    ;;

  hdmi)
    hdmi_only
    ;;

  60)
    set_hdmi_60
    ;;

  75)
    set_hdmi_75
    ;;

  auto)
    start_kanshi
    ;;

  status)
    status
    ;;

  *)
    echo "Uso: $0 {left|right|laptop|hdmi|60|75|auto|status}"
    exit 1
    ;;
esac

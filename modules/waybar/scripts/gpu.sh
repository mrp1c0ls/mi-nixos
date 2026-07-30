#!/usr/bin/env bash

set -u

ICON_ACTIVE="󰢮"
ICON_IDLE="󰾲"
ICON_ERROR="󰜺"

json_escape() {
    local value="$1"

    value="${value//\\/\\\\}"
    value="${value//\"/\\\"}"
    value="${value//$'\n'/\\n}"
    value="${value//$'\r'/}"

    printf '%s' "$value"
}

if ! command -v nvidia-smi >/dev/null 2>&1; then
    printf '{"text":"%s N/A","tooltip":"nvidia-smi no está instalado","class":"unavailable"}\n' \
        "$ICON_ERROR"
    exit 0
fi

if ! gpu_data="$(
    nvidia-smi \
        --query-gpu=name,utilization.gpu,temperature.gpu,memory.used,memory.total \
        --format=csv,noheader,nounits 2>/dev/null
)"; then
    printf '{"text":"%s OFF","tooltip":"No fue posible comunicarse con el controlador NVIDIA","class":"inactive"}\n' \
        "$ICON_IDLE"
    exit 0
fi

gpu_data="$(printf '%s\n' "$gpu_data" | head -n 1)"

if [ -z "$gpu_data" ]; then
    printf '{"text":"%s OFF","tooltip":"La GPU NVIDIA está apagada o suspendida","class":"inactive"}\n' \
        "$ICON_IDLE"
    exit 0
fi

IFS=',' read -r name usage temperature memory_used memory_total <<< "$gpu_data"

name="$(printf '%s' "$name" | xargs)"
usage="$(printf '%s' "$usage" | xargs)"
temperature="$(printf '%s' "$temperature" | xargs)"
memory_used="$(printf '%s' "$memory_used" | xargs)"
memory_total="$(printf '%s' "$memory_total" | xargs)"

usage="${usage:-0}"
temperature="${temperature:-0}"
memory_used="${memory_used:-0}"
memory_total="${memory_total:-0}"

if [ "$usage" -gt 0 ] || [ "$memory_used" -gt 10 ]; then
    css_class="active"
    icon="$ICON_ACTIVE"
else
    css_class="idle"
    icon="$ICON_IDLE"
fi

tooltip="$name
Uso: ${usage}%
Temperatura: ${temperature}°C
VRAM: ${memory_used}/${memory_total} MiB"

tooltip="$(json_escape "$tooltip")"

printf '{"text":"%s %s%%","tooltip":"%s","class":"%s","percentage":%s}\n' \
    "$icon" "$usage" "$tooltip" "$css_class" "$usage"

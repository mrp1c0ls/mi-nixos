let
  local =
    if builtins.pathExists ./local.nix
    then import ./local.nix
    else import ./local.example.nix;
in
{
  # Identidad del equipo
  username = local.username;
  fullName = local.fullName;
  hostname = local.hostname;

  # Ubicación de la configuración
  flakePath = local.flakePath;

  # Localización
  timezone = local.timezone;
  locale = local.locale;
  consoleKeyMap = local.consoleKeyMap;
  keyboardLayout = local.keyboardLayout;

  # Escritorio
  desktop = import ./desktop.nix;

  # Apariencia
  appearance = import ./appearance.nix;

  # Waybar
  waybar = import ./waybar.nix;

  # Fondo de pantalla
  wallpaper = import ./wallpaper.nix;

  # Hardware
  hardware = import ./hardware.nix;
}

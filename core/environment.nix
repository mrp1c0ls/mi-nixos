{ settings, ... }:

{
  environment.sessionVariables = {
    NIXOS_OZONE_WL = "1";
    ELECTRON_OZONE_PLATFORM_HINT = "auto";

    XDG_CURRENT_DESKTOP = settings.desktop.compositor;
    XDG_SESSION_DESKTOP = settings.desktop.compositor;
    XDG_SESSION_TYPE = "wayland";
  };
}

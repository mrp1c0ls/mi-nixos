{ config, pkgs, lib, settings, ... }:

{
  wayland.windowManager.mango = {
    enable = true;

    settings = {
      # ========================================================
      # Atajos
      # ========================================================

      bind = [
        # ----------------------------
        # Aplicaciones
        # ----------------------------
        "SUPER,Return,spawn,${settings.desktop.terminal}"
        "SUPER,e,spawn,${settings.desktop.terminal} -e ${settings.desktop.fileManager}"
        "SUPER,1,spawn,${settings.desktop.launcher}"
        "SUPER,p,spawn,power-menu"
        "SUPER,i,spawn,imv $HOME/Pictures/Screenshots"

        # ----------------------------
        # Ventanas
        # ----------------------------
        "SUPER,w,toggleoverview"
        "SUPER,f,togglemaximizescreen"
        "ALT,q,killclient"
        "SUPER,Escape,togglefloating"
        "SUPER,r,reload_config"
        "SUPER,m,quit"

        # ----------------------------
        # ALT + TAB
        # ----------------------------
        "ALT,Tab,focusstack,next"
        "ALT+SHIFT,Tab,focusstack,prev"

        # ----------------------------
        # Escritorios (Tags)
        # ----------------------------
        "SUPER+CTRL,Right,viewtoright_have_client"
        "SUPER+CTRL,Left,viewtoleft_have_client"

        "SUPER+SHIFT,Right,tagtoright"
        "SUPER+SHIFT,Left,tagtoleft"

        # ----------------------------
        # Monitores
        # ----------------------------
        "SUPER,period,focusmon,right"
        "SUPER,comma,focusmon,left"

        "SUPER+SHIFT,period,tagmon,right"
        "SUPER+SHIFT,comma,tagmon,left"

        # ----------------------------
        # Capturas
        # ----------------------------
        "SUPER,Print,spawn_shell,XDG_CURRENT_DESKTOP=sway QT_QPA_PLATFORM=wayland flameshot gui"
      ];

      # ========================================================
      # Reglas de ventanas
      # ========================================================

      windowrule = [
        "isfloating:1,isoverlay:1,isnoborder:1,isnoshadow:1,width:960,height:540,appid:^yazi-preview$"
      ];

      # ========================================================
      # Teclado
      # ========================================================

      xkb_rules_rules = "evdev";
      xkb_rules_model = "pc105";
      xkb_rules_layout = settings.keyboardLayout;
      xkb_rules_variant = "";
      xkb_rules_options = "";

      # ========================================================
      # Animaciones
      # ========================================================

      animations =
        if settings.appearance.animations
        then 1
        else 0;

      # ========================================================
      # Bordes
      # ========================================================

      borderpx = 2;

      focuscolor = "0x89b4faff";
      bordercolor = "0x45475aff";
      urgentcolor = "0xcba6f7ff";
      dropcolor = "0x89b4fa66";
      splitcolor = "0xcba6f7ff";

      border_radius =
        settings.appearance.borderRadius;

      # ========================================================
      # Blur
      # ========================================================

      blur = 1;

      blur_params = {
        num_passes = 2;
        radius = 5;
        noise = 0.1;
        brightness = 0.95;
        contrast = 1.05;
        saturation = 1.10;
      };

      blur_optimized = 1;
      blur_layer = 1;

      # ========================================================
      # Opacidad
      # ========================================================

      focused_opacity =
        settings.appearance.focusedOpacity;

      unfocused_opacity =
        settings.appearance.unfocusedOpacity;
    };

    # ==========================================================
    # Inicio automático
    # ==========================================================

    autostart_sh = ''
      systemctl --user import-environment \
        DISPLAY \
        WAYLAND_DISPLAY \
        XDG_CURRENT_DESKTOP \
        XDG_SESSION_DESKTOP \
        XDG_SESSION_TYPE

      dbus-update-activation-environment --systemd \
        DISPLAY \
        WAYLAND_DISPLAY \
        XDG_CURRENT_DESKTOP \
        XDG_SESSION_DESKTOP \
        XDG_SESSION_TYPE

      systemctl --user restart kanshi.service &

      waybar &
      nm-applet --indicator &
      blueman-applet &
    '';
  };
}

{ config, pkgs, lib, ... }:

{
  imports = [
    ./modules/mango.nix
    ./modules/ghostty.nix
    ./modules/waybar.nix
    ./modules/packages.nix
    ./modules/walker.nix
    ./modules/eww.nix
    ./modules/monitors.nix
    ./modules/power-menu.nix
  ];

  home.packages = with pkgs; [
    # Herramientas de terminal
    tree
    fastfetch
    htop
    bottom
    cmatrix

    # Terminal y aplicaciones
    ghostty
    firefox
    brave
    inkscape
    krita
    gimp

    # Escritorio Wayland
    waybar
    awww
    bazaar

    # Acceso remoto
    sunshine

    # Credenciales y secretos
    gnome-secrets

    # Capturas de pantalla y edición
    wayshot
    slurp
    swappy

    discord

    # Administrador de archivos
    yazi
    file
    fd
    ripgrep
    jq
    zoxide

    # Previsualización y multimedia
    poppler-utils
    ffmpegthumbnailer
    imagemagick
    exiftool
    unzip
    p7zip
    unrar
    imv
    mpv
    telegram-desktop

    # Gestión de monitores
    wdisplays
    kanshi
    wlr-randr
    wl-mirror

    # Mango Control Center
    (pkgs.callPackage
      ./packages/mango-control-center/package.nix
      { })
  ];

  # ==============================================================
  # Flameshot (captura de pantalla con GUI, backend grim para wlroots)
  # ==============================================================

  services.flameshot = {
       enable = true;
  package = pkgs.flameshot.override { enableWlrSupport = true; };
  settings = {
    General = {
      savePath = "${config.home.homeDirectory}/Pictures/Screenshots";
      savePathFixed = true;
      copyPathAfterSave = true;
      showStartupLaunchMessage = false;
      };
    };
  };

  programs.bash = {
    enable = true;

    shellAliases = {
      rb =
        "sudo nixos-rebuild switch --flake /etc/nixos#NIXDELL";

      update =
        "sudo nix flake update /etc/nixos && sudo nixos-rebuild switch --flake /etc/nixos#NIXDELL";

      clean =
        "nix store gc";
    };
  };

  xdg.userDirs = {
    enable = true;
    createDirectories = true;
  };

  home.sessionVariables = {
    XDG_CURRENT_DESKTOP = "mango";
    XDG_SESSION_DESKTOP = "mango";
    XDG_SESSION_TYPE = "wayland";

    NIXOS_OZONE_WL = "1";
    ELECTRON_OZONE_PLATFORM_HINT = "auto";
    MOZ_ENABLE_WAYLAND = "1";

    QT_QPA_PLATFORM = "wayland;xcb";
    SDL_VIDEODRIVER = "wayland";

    XDG_DATA_DIRS =
      "/home/jorge/.local/share/flatpak/exports/share:"
      + "/var/lib/flatpak/exports/share:"
      + "/run/current-system/sw/share:"
      + "/etc/profiles/per-user/jorge/share";
  };

  systemd.user.services.awww-daemon = {
    Unit = {
      Description = "Awww wallpaper daemon";
      After = [ "graphical-session.target" ];
      PartOf = [ "graphical-session.target" ];
    };

    Service = {
      Type = "simple";
      ExecStart = "${pkgs.awww}/bin/awww-daemon";
      Restart = "on-failure";
      RestartSec = 2;

      Environment = [
        "XDG_RUNTIME_DIR=%t"
        "WAYLAND_DISPLAY=wayland-0"
      ];
    };

    Install = {
      WantedBy = [ "graphical-session.target" ];
    };
  };

  systemd.user.services.mango-wallpaper = {
    Unit = {
      Description =
        "Restaurar fondos por monitor de Mango Control Center";

      After = [
        "graphical-session.target"
        "awww-daemon.service"
      ];

      Requires = [ "awww-daemon.service" ];
      PartOf = [ "graphical-session.target" ];
    };

    Service = {
      Type = "oneshot";

      Environment = [
        "XDG_RUNTIME_DIR=%t"
        "WAYLAND_DISPLAY=wayland-0"
      ];

      ExecStart = pkgs.writeShellScript
        "restore-mango-wallpapers"
        ''
          wallpaper_directory="$HOME/.config/mango-control-center/wallpapers"

          if [ ! -d "$wallpaper_directory" ]; then
            exit 0
          fi

          for attempt in $(${pkgs.coreutils}/bin/seq 1 50); do
            if ${pkgs.awww}/bin/awww query \
              >/dev/null 2>&1
            then
              break
            fi

            ${pkgs.coreutils}/bin/sleep 0.1
          done

          for state_file in "$wallpaper_directory"/*; do
            if [ ! -f "$state_file" ]; then
              continue
            fi

            output="$(${pkgs.coreutils}/bin/basename \
              "$state_file")"

            wallpaper="$(${pkgs.coreutils}/bin/cat \
              "$state_file")"

            if [ ! -f "$wallpaper" ]; then
              echo "El fondo guardado no existe: $wallpaper"
              continue
            fi

            ${pkgs.awww}/bin/awww img \
              --outputs "$output" \
              --transition-type fade \
              --transition-duration 1 \
              "$wallpaper" || true
          done
        '';
    };

    Install = {
      WantedBy = [ "graphical-session.target" ];
    };
  };

  home.stateVersion = "26.05";
}

{ config, pkgs, lib, settings, ... }:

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

  home.username = settings.username;
  home.homeDirectory = "/home/${settings.username}";

  home.packages = with pkgs; [
    #NIXIA
    rustc
    cargo
    rustfmt
    clippy
    gcc
    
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

  ############################################################
  ## Flameshot
  ############################################################

  services.flameshot = {
    enable = true;

    package =
      pkgs.flameshot.override {
        enableWlrSupport = true;
      };

    settings = {
      General = {
        savePath =
          "${config.home.homeDirectory}/Pictures/Screenshots";

        savePathFixed = true;
        copyPathAfterSave = true;
        showStartupLaunchMessage = false;
      };
    };
  };

  ############################################################
  ## Bash
  ############################################################

  programs.bash = {
    enable = true;
   
    initExtra = ''
    export PATH="$HOME/.local/bin:$PATH"
    export NIXIA_PROJECT_ROOT="$HOME/Proyectos/mi-nixos"
     '';
 
   shellAliases = {
      rb = "sudo nixos-rebuild switch --flake /home/${settings.username}/Proyectos/mi-nixos#${settings.hostname}";
      
    test-config =
        "sudo nixos-rebuild test --flake ${settings.flakePath}#${settings.hostname}";

      update =
        "sudo nix flake update ${settings.flakePath} && sudo nixos-rebuild switch --flake ${settings.flakePath}#${settings.hostname}";

      clean =
        "nix store gc";
    };
  };

  ############################################################
  ## Directorios XDG
  ############################################################

  xdg.userDirs = {
    enable = true;
    createDirectories = true;
  };

  ############################################################
  ## Variables de sesión
  ############################################################

  home.sessionVariables = {
    XDG_CURRENT_DESKTOP = settings.desktop.compositor;
    XDG_SESSION_DESKTOP = settings.desktop.compositor;
    XDG_SESSION_TYPE = "wayland";

    NIXOS_OZONE_WL = "1";
    ELECTRON_OZONE_PLATFORM_HINT = "auto";
    MOZ_ENABLE_WAYLAND = "1";

    QT_QPA_PLATFORM = "wayland;xcb";
    SDL_VIDEODRIVER = "wayland";

    XDG_DATA_DIRS =
      "${config.home.homeDirectory}/.local/share/flatpak/exports/share:"
      + "/var/lib/flatpak/exports/share:"
      + "/run/current-system/sw/share:"
      + "/etc/profiles/per-user/${settings.username}/share";
  };

  ############################################################
  ## Awww
  ############################################################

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

  ############################################################
  ## Restauración de fondos
  ############################################################

  systemd.user.services.mango-wallpaper = {
    Unit = {
      Description = "Aplicar el fondo configurado por Nixia";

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
        "apply-nixia-wallpaper"
        ''
          wallpaper=${lib.escapeShellArg settings.wallpaper.path}

          if [ ! -f "$wallpaper" ]; then
            echo "El fondo configurado no existe: $wallpaper"
            exit 1
          fi

          for attempt in $(${pkgs.coreutils}/bin/seq 1 50); do
            if ${pkgs.awww}/bin/awww query >/dev/null 2>&1; then
              break
            fi

            ${pkgs.coreutils}/bin/sleep 0.1
          done

          ${pkgs.awww}/bin/awww img \
            --transition-type fade \
            --transition-duration 1 \
            "$wallpaper"
        '';
    };

    Install = {
      WantedBy = [ "graphical-session.target" ];
    };
  };


systemd.user.services.lxqt-policykit-agent = {
  Unit = {
    Description = "Agente gráfico de autenticación Polkit";
    After = [ "graphical-session.target" ];
    PartOf = [ "graphical-session.target" ];
  };

  Service = {
    ExecStart = "${pkgs.lxqt.lxqt-policykit}/bin/lxqt-policykit-agent";
    Restart = "on-failure";
    RestartSec = 2;
  };

  Install = {
    WantedBy = [ "graphical-session.target" ];
  };
};


  home.stateVersion = "26.05";
}

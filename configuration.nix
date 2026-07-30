{ config, lib, pkgs, settings, ... }:

{
  imports = [
    ./hardware-configuration.nix
    ./modules/bluetooth.nix
  ];

  ############################################################
  ## xdg-desktop-portal-wlr 0.7.1
  ############################################################

  nixpkgs.overlays = [
    (final: prev: {
      xdg-desktop-portal-wlr =
        prev.xdg-desktop-portal-wlr.overrideAttrs (_old: {
          version = "0.7.1";

          src = prev.fetchFromGitHub {
            owner = "emersion";
            repo = "xdg-desktop-portal-wlr";
            rev = "v0.7.1";
            hash = "sha256-GIIDeZMIGUiZV0IUhcclRVThE5LKaqVc5VwnNT8beNU=";
          };
        });
    })
  ];

  ############################################################
  ## Bootloader
  ############################################################

  boot.kernelPackages = pkgs.linuxPackages_latest;

  boot.loader.systemd-boot.enable = true;
  boot.loader.efi.canTouchEfiVariables = true;

  ############################################################
  ## Red
  ############################################################

  networking.hostName = settings.hostname;
  networking.networkmanager.enable = true;

  ############################################################
  ## Localización
  ############################################################

  time.timeZone = settings.timezone;

  i18n.defaultLocale = settings.locale;

  console.keyMap = settings.consoleKeyMap;

  ############################################################
  ## Video Intel + NVIDIA
  ############################################################

  hardware.graphics = {
    enable = true;
    enable32Bit = true;
  };

  services.xserver.videoDrivers = [
    "nvidia"
  ];

  hardware.nvidia = {
    modesetting.enable = true;

    open = false;

    package =
      config.boot.kernelPackages.nvidiaPackages.legacy_580;

    powerManagement = {
      enable = true;
      finegrained = false;
    };

    nvidiaSettings = true;

    prime = {
      intelBusId = "PCI:0@0:2:0";
      nvidiaBusId = "PCI:1@0:0:0";

      offload = {
        enable = true;
        enableOffloadCmd = true;
      };
    };
  };

  hardware.enableRedistributableFirmware = true;

  ############################################################
  ## Audio
  ############################################################

  security.rtkit.enable = true;

  services.pipewire = {
    enable = true;

    alsa.enable = true;
    alsa.support32Bit = true;

    pulse.enable = true;
    jack.enable = true;
  };

  ############################################################
  ## Portales Wayland
  ############################################################

  xdg.portal = {
    enable = true;

    wlr.enable = true;

    extraPortals = with pkgs; [
      xdg-desktop-portal-gtk
    ];

    config = {
      mango = {
        default = [
          "gtk"
        ];

        "org.freedesktop.impl.portal.ScreenCast" = [
          "wlr"
        ];

        "org.freedesktop.impl.portal.Screenshot" = [
          "wlr"
        ];

        "org.freedesktop.impl.portal.FileChooser" = [
          "gtk"
        ];

        "org.freedesktop.impl.portal.OpenURI" = [
          "gtk"
        ];
      };

      common = {
        default = [
          "gtk"
        ];

        "org.freedesktop.impl.portal.ScreenCast" = [
          "wlr"
        ];

        "org.freedesktop.impl.portal.Screenshot" = [
          "wlr"
        ];
      };
    };
  };

  ############################################################
  ## Variables Wayland
  ############################################################

  environment.sessionVariables = {
    NIXOS_OZONE_WL = "1";
    ELECTRON_OZONE_PLATFORM_HINT = "auto";

    XDG_CURRENT_DESKTOP = settings.desktop.compositor;
    XDG_SESSION_DESKTOP = settings.desktop.compositor;
    XDG_SESSION_TYPE = "wayland";
  };

  ############################################################
  ## Sunshine
  ############################################################

  services.udev.extraRules = ''
    KERNEL=="uinput", SUBSYSTEM=="misc", OPTIONS+="static_node=uinput", TAG+="uaccess", GROUP="input", MODE="0660"
  '';

  services.sunshine = {
    enable = true;
    capSysAdmin = true;
    openFirewall = true;
  };

  systemd.user.services.sunshine = {
    serviceConfig = {
      Environment = [
        "XDG_SESSION_TYPE=wayland"
        "XDG_CURRENT_DESKTOP=${settings.desktop.compositor}"
        "XDG_SESSION_DESKTOP=${settings.desktop.compositor}"
      ];
    };
  };

  ############################################################
  ## Usuario
  ############################################################

  users.users.${settings.username} = {
    isNormalUser = true;

    description = settings.fullName;

    extraGroups = [
      "wheel"
      "video"
      "audio"
      "input"
      "networkmanager"
    ];
  };

  ############################################################
  ## Nix
  ############################################################

  nix.settings.experimental-features = [
    "nix-command"
    "flakes"
  ];

  nixpkgs.config.allowUnfree = true;

  ############################################################
  ## Home Manager
  ############################################################

  home-manager.useGlobalPkgs = true;
  home-manager.useUserPackages = true;

  home-manager.users.${settings.username} =
    import ./home.nix;

  ############################################################
  ## Paquetes
  ############################################################

  environment.systemPackages = with pkgs; [
    vim
    wget

    pciutils
    usbutils
    kmod
    dmidecode
    lm_sensors

    v4l-utils
    ffmpeg
    libcamera

    mesa
    mesa-demos
    vulkan-tools
    libglvnd

    wmenu
    wl-clipboard
    grim
    slurp
    swaybg
    waypipe
    wev

    flatpak
    dbus
    virglrenderer

    git
    gh
    git-lfs
  ];

  ############################################################
  ## Fuentes
  ############################################################

  fonts.packages = with pkgs; [
    nerd-fonts.jetbrains-mono
  ];

  ############################################################
  ## Servicios
  ############################################################

  services.openssh.enable = true;

  programs.mango.enable = true;

  services.flatpak.enable = true;

  ############################################################
  ## Estado
  ############################################################

  system.stateVersion = "26.05";
}

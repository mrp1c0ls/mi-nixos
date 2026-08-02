{ config, lib, pkgs, settings, ... }:

{
 imports = [
    ./hardware-configuration.nix
    ./core/networking.nix
    ./core/locale.nix
    ./core/audio.nix
    ./core/fonts.nix
    ./core/environment.nix
    ./modules/bluetooth.nix
    ./modules/nixia/ollama.nix
    ./modules/htop.nix
    ./modules/docker.nix
  ];
  ++ lib.optional
    (settings.hardware.profile == "nvidia-hybrid")
    ./profiles/hardware/nvidia-hybrid.nix;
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
    lxqt.lxqt-policykit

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
  ## Servicios
  ############################################################

  services.openssh.enable = true;

  programs.mango.enable = true;

  services.flatpak.enable = true;
  
  security.polkit.enable = true;
  
  security.polkit.enablePkexecWrapper = true;
  ############################################################
  ## Estado
  ############################################################

  system.stateVersion = "26.05";
}

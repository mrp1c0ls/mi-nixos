{ pkgs, ... }:

{
  home.packages = with pkgs; [
    # Escritorio
    waybar
    nerd-fonts.jetbrains-mono
    pavucontrol
    brightnessctl
    playerctl
    networkmanagerapplet
    networkmanager_dmenu

    # Gestor de archivos
    yazi

    # Herramientas que Yazi usa para buscar y mostrar información
    file
    fd
    ripgrep
    jq
    zoxide

    # Vistas previas
    poppler-utils
    ffmpegthumbnailer
    imagemagick

    # Archivos comprimidos
    unzip
    p7zip
    unrar

    # Aplicaciones para abrir archivos
    imv
    mpv
    zathura
  ];
}

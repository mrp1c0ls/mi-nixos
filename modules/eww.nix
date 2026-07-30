{ config, pkgs, ... }:

{
  programs.eww = {
    enable = true;
    package = pkgs.eww;

    yuckConfig = builtins.readFile ./eww/eww.yuck;
    scssConfig = builtins.readFile ./eww/eww.scss;
  };

  home.packages = with pkgs; [
    jq
    brightnessctl
    playerctl
    networkmanager
    wireplumber
    bluez

    kanshi
    wlr-randr
    libnotify
  ];

  xdg.configFile = {
    "eww/scripts/system-info.sh" = {
      source = ./eww/scripts/system-info.sh;
      executable = true;
    };

    "eww/scripts/toggle-control-center.sh" = {
      source = ./eww/scripts/toggle-control-center.sh;
      executable = true;
    };

    "eww/scripts/monitors.sh" = {
      source = ./eww/scripts/monitors.sh;
      executable = true;
    };
  };
}

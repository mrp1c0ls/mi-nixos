{ pkgs, ... }:

let
  powerMenu = pkgs.writeShellScriptBin "power-menu" ''
    exec ${pkgs.wlogout}/bin/wlogout \
      --buttons-per-row 2 \
      --column-spacing 22 \
      --row-spacing 22 \
      --margin-top 250 \
      --margin-bottom 250 \
      --margin-left 500 \
      --margin-right 500 \
      --no-span
  '';

  logoutImage = ../assets/power-menu/logout.png;
  suspendImage = ../assets/power-menu/suspend.png;
  rebootImage = ../assets/power-menu/reboot.png;
  shutdownImage = ../assets/power-menu/shutdown.png;
in
{
  home.packages = [
    powerMenu
  ];

  programs.wlogout = {
    enable = true;

    layout = [
      {
        label = "logout";
        action = "mmsg -d quit";
        text = "Cerrar sesión";
        keybind = "e";
      }

      {
        label = "suspend";
        action = "systemctl suspend";
        text = "Suspender";
        keybind = "s";
      }

      {
        label = "reboot";
        action = "systemctl reboot";
        text = "Reiniciar";
        keybind = "r";
      }

      {
        label = "shutdown";
        action = "systemctl poweroff";
        text = "Apagar";
        keybind = "p";
      }
    ];

    style = ''
      * {
        font-family: "JetBrainsMono Nerd Font";
        font-size: 17px;
        font-weight: 600;
      }

      window {
        background-color: rgba(17, 17, 27, 0.58);
      }

      button {
        color: #cdd6f4;
        background-color: rgba(30, 30, 46, 0.96);

        border: 2px solid #45475a;
        border-radius: 20px;

        margin: 0;
        padding: 95px 24px 24px 24px;

        min-width: 220px;
        min-height: 120px;

        background-repeat: no-repeat;
        background-position: center 24px;
        background-size: 58px;

        box-shadow: 0 10px 28px rgba(0, 0, 0, 0.45);

        transition:
          background-color 160ms ease,
          border-color 160ms ease,
          color 160ms ease;
      }

      button:hover,
      button:focus {
        color: #11111b;
        background-color: #89b4fa;
        border-color: #cba6f7;
        outline: none;
      }

      button:active {
        color: #11111b;
        background-color: #f9e2af;
        border-color: #fab387;
        box-shadow:
          0 0 0 8px rgba(250, 179, 135, 0.22),
          0 0 36px rgba(250, 179, 135, 0.70);
      }

      #logout {
        background-image: url("${logoutImage}");
      }

      #suspend {
        background-image: url("${suspendImage}");
      }

      #reboot {
        background-image: url("${rebootImage}");
      }

      #shutdown {
        background-image: url("${shutdownImage}");
      }

      #logout:hover,
      #logout:focus {
        background-color: #cba6f7;
      }

      #suspend:hover,
      #suspend:focus {
        background-color: #94e2d5;
      }

      #reboot:hover,
      #reboot:focus {
        background-color: #fab387;
      }

      #shutdown:hover,
      #shutdown:focus {
        background-color: #f38ba8;
      }
    '';
  };
}

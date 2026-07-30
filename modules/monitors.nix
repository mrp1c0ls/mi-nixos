{ config, pkgs, lib, ... }:

{
  services.kanshi = {
    enable = true;

    settings = [
      # --------------------------------------------------------
      # Perfil: solamente la pantalla de la laptop
      # --------------------------------------------------------
      {
        profile = {
          name = "laptop";

          outputs = [
            {
              criteria = "eDP-1";
              status = "enable";
              mode = "1920x1080@60.052Hz";
              position = "0,0";
              scale = 1.0;
              transform = "normal";
            }
          ];
        };
      }

      # --------------------------------------------------------
      # Perfil: laptop + monitor HDMI extendido a la izquierda
      # --------------------------------------------------------
      {
        profile = {
          name = "extendido";

          outputs = [
            {
              criteria = "eDP-1";
              status = "enable";
              mode = "1920x1080@60.052Hz";
              position = "1920,0";
              scale = 1.0;
              transform = "normal";
            }

            {
              criteria = "HDMI-A-4";
              status = "enable";
              mode = "1920x1080@75.001Hz";
              position = "0,0";
              scale = 1.0;
              transform = "normal";
            }
          ];
        };
      }
    ];
  };
}

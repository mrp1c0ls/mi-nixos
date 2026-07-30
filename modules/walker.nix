{ ... }:

{
  programs.walker = {
    enable = true;

    # Lo desactivamos temporalmente porque el servicio estaba
    # arrancando antes de disponer de WAYLAND_DISPLAY.
    runAsService = false;

    config = {
      theme = "nixdell";

      close_when_open = true;
      selection_wrap = true;

      placeholders.default = {
        input = "Buscar";
        list = "Sin resultados";
      };
    };

    themes.nixdell = {
      style = ''
        @define-color window_bg_color #1e1e2e;
        @define-color accent_bg_color #45475a;
        @define-color theme_fg_color #cdd6f4;
        @define-color error_bg_color #f38ba8;
        @define-color error_fg_color #1e1e2e;

        * {
          all: unset;
          font-family: "JetBrainsMono Nerd Font";
        }

        scrollbar {
          opacity: 0;
        }

        /*
         * Mango 0.14.4 muestra artefactos con la sombra
         * del tema predeterminado de Walker.
         */
        .box-wrapper {
          background: @window_bg_color;
          padding: 20px;
          border-radius: 20px;
          border: 1px solid @accent_bg_color;

          box-shadow: none;
        }

        .search-container {
          border-radius: 10px;
        }

        .input {
          background: #313244;
          color: @theme_fg_color;
          caret-color: @theme_fg_color;

          padding: 12px;
          border-radius: 10px;
        }

        .input placeholder {
          opacity: 0.55;
        }

        .input selection {
          background: @accent_bg_color;
        }

        .list {
          color: @theme_fg_color;
        }

        .item-box {
          padding: 10px;
          border-radius: 10px;
        }

        child:selected .item-box,
        row:selected .item-box {
          background: alpha(@accent_bg_color, 0.65);
        }

        .item-subtext {
          font-size: 12px;
          opacity: 0.55;
        }

        .item-quick-activation {
          background: alpha(@accent_bg_color, 0.55);
          border-radius: 5px;
          padding: 10px;
        }

        .keybinds {
          padding-top: 10px;
          border-top: 1px solid @accent_bg_color;
          font-size: 12px;
          color: @theme_fg_color;
        }

        .keybind-button {
          opacity: 0.55;
        }

        .keybind-label {
          padding: 2px 4px;
          border-radius: 4px;
          border: 1px solid @theme_fg_color;
        }

        .keybind-bind {
          opacity: 0.35;
        }

        .error {
          padding: 10px;
          background: @error_bg_color;
          color: @error_fg_color;
        }
      '';
    };
  };
}

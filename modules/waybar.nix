{ ... }:

{
  programs.waybar = {
    enable = true;
  };

  home.file = {
    ".config/waybar/config.jsonc".source =
      ./waybar/config.jsonc;

    ".config/waybar/style.css".source =
      ./waybar/style.css;

    ".config/waybar/colors.css".source =
      ./waybar/colors.css;

    ".config/waybar/scripts".source =
      ./waybar/scripts;
  };
}

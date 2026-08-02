{ settings, ... }:

let
  waybarOpacity = builtins.toString settings.waybar.opacity;

  originalStyle =
    builtins.readFile ./waybar/style.css;

  generatedStyle =
    builtins.replaceStrings
      [
        "@base90"
        "@base95"
      ]
      [
        "alpha(@base, ${waybarOpacity})"
        "alpha(@base, ${waybarOpacity})"
      ]
      originalStyle;
in
{
  programs.waybar = {
    enable = true;
  };

  home.file = {
    ".config/waybar/config.jsonc".source =
      ./waybar/config.jsonc;

    ".config/waybar/style.css".text =
      generatedStyle;

    ".config/waybar/colors.css".source =
      ./waybar/colors.css;

    ".config/waybar/scripts".source =
      ./waybar/scripts;
  };
}

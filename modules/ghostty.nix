{ pkgs, ... }:

{
  programs.ghostty = {
    enable = true;

    settings = {
  #  background-image = "/home/jorge/Pictures/shel.jpg";
   # background-image-opacity = 0.11;
   # background-image-fit = "stretch";
      #theme = "Catppuccin Mocha";

      font-family = "JetBrainsMono Nerd Font";
      font-size = 12;
      background = "#080808";
      foreground = "#29B300";
      background-opacity = 0.88;

      window-padding-x = 5;
      window-padding-y = 5;

      cursor-style = "block";

      confirm-close-surface = false;

      gtk-titlebar = false;
    };
  };
}

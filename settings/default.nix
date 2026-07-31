{
  # Identidad del equipo
  username = "jorge";
  fullName = "Jorge";
  hostname = "NIXDELL";

  # Ubicación de la configuración
flakePath = "/home/jorge/Proyectos/mi-nixos";
  # Localización
  timezone = "America/Matamoros";
  locale = "es_MX.UTF-8";
  consoleKeyMap = "la-latin1";
  keyboardLayout = "latam";

  # Escritorio predeterminado
 /* desktop = {
    compositor = "mango";
    terminal = "ghostty";
    launcher = "walker";
    fileManager = "yazi";
    browser = "brave";
  };*/

   desktop = import ./desktop.nix;
  appearance = import ./appearance.nix;
  hardware = import ./hardware.nix;  
}

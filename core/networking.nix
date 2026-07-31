{ settings, ... }:

{
  networking.hostName = settings.hostname;
  networking.networkmanager.enable = true;
}

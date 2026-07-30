{ config, pkgs, ... }:

{
  ############################################################
  ## Gráficos Intel + NVIDIA híbrida
  ############################################################

  hardware.graphics = {
    enable = true;
    enable32Bit = true;
  };

  services.xserver.videoDrivers = [
    "nvidia"
  ];

  hardware.nvidia = {
    modesetting.enable = true;

    open = false;

    package =
      config.boot.kernelPackages.nvidiaPackages.legacy_580;

    powerManagement = {
      enable = true;
      finegrained = false;
    };

    nvidiaSettings = true;

    prime = {
      intelBusId = "PCI:0@0:2:0";
      nvidiaBusId = "PCI:1@0:0:0";

      offload = {
        enable = true;
        enableOffloadCmd = true;
      };
    };
  };

  hardware.enableRedistributableFirmware = true;

  environment.systemPackages = with pkgs; [
    mesa
    mesa-demos
    vulkan-tools
    libglvnd
  ];
}

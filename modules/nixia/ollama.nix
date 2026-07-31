{ pkgs, ... }:

{
  services.ollama = {
    enable = true;

    # Nixia solo se comunicará localmente con Ollama.
    host = "127.0.0.1";
    port = 11434;

    # Empezaremos utilizando CPU.
    package = pkgs.ollama-cpu;
  };

  environment.systemPackages = with pkgs; [
    ollama
    curl
  ];
}

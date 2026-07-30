{
  lib,
  rustPlatform,
  pkg-config,
  gtk4,
  glib,
  wrapGAppsHook4,
  adwaita-icon-theme,
  hicolor-icon-theme,
  librsvg,
  wlr-randr,
  kanshi,
  wireplumber,
  bluez,
  blueman,
  util-linux,
  networkmanager,
  networkmanagerapplet,
  brightnessctl,
  awww,
  procps,
  fastfetch,
  mango,
  ghostty,
  bash,
}:

rustPlatform.buildRustPackage {
  pname = "mango-control-center";
  version = "0.1.0";

  src = lib.cleanSource ./.;

  cargoLock = {
    lockFile = ./Cargo.lock;
  };

  nativeBuildInputs = [
    pkg-config
    wrapGAppsHook4
  ];

  buildInputs = [
    gtk4
    glib
    adwaita-icon-theme
    hicolor-icon-theme
    librsvg
  ];

  postInstall = ''
    mkdir -p $out/share/applications

    cat > $out/share/applications/mango-control-center.desktop <<'EOF'
[Desktop Entry]
Type=Application
Version=1.0
Name=Mango Control Center
GenericName=System Settings
Comment=Centro de control para MangoWM
Exec=mango-control-center
Icon=preferences-system
Terminal=false
Categories=Settings;
Keywords=MangoWM;Settings;Display;Monitor;Audio;Bluetooth;Network;Power;Appearance;Wallpaper;System;
StartupNotify=true
EOF
  '';

  preFixup = ''
    gappsWrapperArgs+=(
      --prefix PATH : ${
        lib.makeBinPath [
          wlr-randr
          kanshi
          wireplumber
          bluez
          blueman
          util-linux
          networkmanager
          networkmanagerapplet
          brightnessctl
          awww
          procps
          fastfetch
          mango
          ghostty
          bash
        ]
      }

      --prefix XDG_DATA_DIRS : "${
        lib.makeSearchPath "share" [
          adwaita-icon-theme
          hicolor-icon-theme
        ]
      }"
    )
  '';

  meta = {
    description = "Centro de control nativo para MangoWM";
    homepage = "https://github.com/";
    license = lib.licenses.mit;
    mainProgram = "mango-control-center";
    platforms = lib.platforms.linux;
  };
}

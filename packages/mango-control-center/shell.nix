{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  packages = with pkgs; [
    cargo
    rustc
    rust-analyzer
    rustfmt

    gcc
    pkg-config

    gtk4
    glib
    pango
    cairo
    gdk-pixbuf
    graphene
  ];

  shellHook = ''
    echo
    echo "Entorno de desarrollo: Mango Control Center"
    echo "Rust: $(rustc --version)"
    echo "Cargo: $(cargo --version)"
    echo
  '';
}

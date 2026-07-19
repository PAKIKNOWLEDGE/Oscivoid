{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    cargo
    rustc
    rust-analyzer
    clippy
    rustfmt
  ];

  shellHook = ''
    echo "Rust development environment loaded"
    echo "cargo version: $(cargo --version)"
  '';
}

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
    echo ""
    echo "To build a static musl binary:"
    echo "  nix-build -A oscivoid-musl"
    echo "To run normally:"
    echo "  cargo run"
  '';
}

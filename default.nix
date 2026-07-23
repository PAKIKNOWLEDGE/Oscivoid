{ pkgs ? import <nixpkgs> {} }:

let
  version = "0.2.0";
  src = ./.;

  # 常规动态构建
  oscivoid = pkgs.rustPlatform.buildRustPackage {
    pname = "oscivoid";
    inherit version src;

    cargoLock.lockFile = ./Cargo.lock;

    postInstall = ''
      cp ${src}/config.toml $out/share/oscivoid/config.toml 2>/dev/null || true
    '';

    meta = with pkgs.lib; {
      description = "Pixel-style digital clock TUI app";
      license = licenses.mit;
      maintainers = [];
      platforms = platforms.linux;
    };
  };

  # 静态 musl 构建（全发行版通用）
  oscivoid-musl = pkgs.pkgsCross.musl64.rustPlatform.buildRustPackage {
    pname = "oscivoid";
    inherit version src;

    cargoLock.lockFile = ./Cargo.lock;

    # 静态编译
    RUSTFLAGS = "-C target-feature=+crt-static";

    meta = with pkgs.lib; {
      description = "Pixel-style digital clock TUI app (static musl)";
      license = licenses.mit;
      maintainers = [];
      platforms = [ "x86_64-linux" ];
    };
  };
in
{
  inherit oscivoid oscivoid-musl;
}

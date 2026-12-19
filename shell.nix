let
  sources = import ./npins;
  pkgs = import sources.nixpkgs { };
in
pkgs.mkShell {
  packages = with pkgs; [
    cargo
    cargo-llvm-cov
    cargo-nextest
    clippy
    rust-analyzer
    rustc
    rustfmt
  ];

  RUST_BACKTRACE = "1";
  RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

  # https://github.com/arrterian/nix-env-selector/issues/95
  shellHook = ''
    unset TEMP TMP TEMPDIR TMPDIR
  '';
}

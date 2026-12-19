{
  description = "A very basic flake";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
  };

  outputs =
    inputs:
    let
      inherit (inputs.nixpkgs) lib;
    in
    {
      packages = builtins.mapAttrs (system: pkgs: {
        default =
          let
            cargoToml = lib.fromTOML (builtins.readFile ./Cargo.toml);
          in
          pkgs.rustPlatform.buildRustPackage {
            pname = cargoToml.package.name;
            version = cargoToml.package.version;

            src = lib.sources.sourceByGlobs ./. [
              "Cargo.*"
              "src/**"
            ];

            cargoLock.lockFile = ./Cargo.lock;
          };
      }) inputs.nixpkgs.legacyPackages;

      devShells = builtins.mapAttrs (system: pkgs: {
        default = pkgs.mkShell {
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
        };
      }) inputs.nixpkgs.legacyPackages;
    };
}

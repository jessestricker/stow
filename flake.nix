{
  description = "A very basic flake";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
  };

  outputs =
    { nixpkgs, ... }:
    let
      inherit (nixpkgs) lib;

      forEachSystem =
        f:
        lib.genAttrs [ "aarch64-darwin" "aarch64-linux" "x86_64-linux" ] (
          system: f nixpkgs.legacyPackages.${system}
        );
    in
    {
      packages = forEachSystem (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage (
          finalAttrs:
          let
            cargoToml = lib.importTOML "${finalAttrs.src}/Cargo.toml";
          in
          {
            pname = cargoToml.package.name;
            version = cargoToml.workspace.package.version;

            src = lib.sources.sourceByGlobs ./. [
              "Cargo.*"
              "libstow/**"
              "src/**"
            ];

            cargoLock.lockFile = "${finalAttrs.src}/Cargo.lock";

            nativeBuildInputs = [ pkgs.installShellFiles ];
            postInstall = ''
              installShellCompletion --cmd $pname \
                --bash <(STOW_COMPLETE=bash $out/bin/$pname) \
                --fish <(STOW_COMPLETE=fish $out/bin/$pname) \
                --zsh  <(STOW_COMPLETE=zsh $out/bin/$pname)
            '';
          }
        );
      });

      devShells = forEachSystem (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            cargo
            cargo-llvm-cov
            cargo-nextest
            clippy
            llvmPackages_23.libllvm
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
      });
    };
}

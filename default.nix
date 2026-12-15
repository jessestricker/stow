let
  sources = import ./npins;
  pkgs = import sources.nixpkgs { };
in
(pkgs.callPackage ./package.nix { })
// {
  shell = pkgs.mkShell {
    packages = with pkgs; [
      cargo
      clippy
      rust-analyzer
      rustc
      rustfmt
    ];

    RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

    # https://github.com/arrterian/nix-env-selector/issues/95
    shellHook = ''
      unset TEMP TMP TEMPDIR TMPDIR
    '';
  };
}

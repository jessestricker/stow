{
  lib,
  rustPlatform,
}:
let
  cargoToml = lib.fromTOML (builtins.readFile ./Cargo.toml);
in
rustPlatform.buildRustPackage {
  pname = cargoToml.package.name;
  version = cargoToml.package.version;

  src = lib.sources.sourceByGlobs ./. [
    "Cargo.*"
    "src/**"
  ];

  cargoLock.lockFile = ./Cargo.lock;
}

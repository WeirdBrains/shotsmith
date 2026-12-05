{
  description = "Shotsmith: make App Store and Google Play screenshots";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      # The prebuilt release (packaging/nix/release.json): `shotsmith` with the desktop entry and icons,
      # `shotsmith-standalone` with the binaries, man pages and completions only.
      packages = forAll (pkgs: rec {
        shotsmith = pkgs.callPackage ./packaging/nix/package.nix { };
        shotsmith-standalone = pkgs.callPackage ./packaging/nix/package.nix { desktop = false; };
        default = shotsmith;
      });

      apps = forAll (pkgs: {
        default = {
          type = "app";
          program = "${self.packages.${pkgs.stdenv.hostPlatform.system}.shotsmith}/bin/shotsmith";
          meta.description = "The shotsmith command line";
        };
        editor = {
          type = "app";
          program = "${self.packages.${pkgs.stdenv.hostPlatform.system}.shotsmith}/bin/shotsmith-editor";
          meta.description = "The Shotsmith desktop editor";
        };
      });
    };
}

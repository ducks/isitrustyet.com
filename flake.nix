{
  description = "Is It Rust Yet? development and build environment";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { self, nixpkgs }:
    let systems = [ "x86_64-linux" "aarch64-linux" ];
        each = f: nixpkgs.lib.genAttrs systems (system: f (import nixpkgs { inherit system; }));
    in {
      devShells = each (pkgs: { default = pkgs.mkShell {
        packages = with pkgs; [ cargo rustc rustfmt clippy gcc gnumake git curl python3 nodejs chromium ];
      }; });
      packages = each (pkgs: { default = pkgs.rustPlatform.buildRustPackage {
        pname = "isitrustyet"; version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
        src = pkgs.lib.cleanSource ./.;
        cargoLock.lockFile = ./Cargo.lock;
        postInstall = ''
          mkdir -p $out/share/isitrustyet
          cp -r data static config.toml $out/share/isitrustyet/
        '';
      }; });
    };
}

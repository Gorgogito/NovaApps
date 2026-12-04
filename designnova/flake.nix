{
  description = "DesignNova — page layout and publishing, a free alternative to InDesign, in pure Rust";

  inputs = {
    # DesignNova needs edition 2024 and rustc ≥ 1.95, so the flake tracks unstable. Consumers on a
    # release channel can retarget it: `inputs.designnova.inputs.nixpkgs.follows = "nixpkgs";`
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    # Optional build input of the repository: the fonts that the build embeds when `NOVA_FONTS_DIR`
    # is set. Official releases always build with them; without them everything works but some
    # scripts have no glyphs. Pinned to the revision the release workflow uses — bump deliberately
    # (`nix flake update nova-fonts`).
    nova-fonts = {
      url = "github:Gorgogito/NovaApps/abb83316d96aa59c1cf64784289e378fe9fa5695";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      nova-fonts,
    }:
    let
      inherit (nixpkgs) lib;

      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];

      # The AppStream metadata carries a release date. The flake source's own commit date is
      # reproducible, unlike "now"; a tarball or dirty tree without one falls back to the epoch.
      buildDate =
        let
          d = self.lastModifiedDate or "";
        in
        if builtins.stringLength d >= 8 then
          "${builtins.substring 0 4 d}-${builtins.substring 4 2 d}-${builtins.substring 6 2 d}"
        else
          "1970-01-01";

      packageArgs = {
        inherit nova-fonts buildDate;
      };

      forAllSystems = f: lib.genAttrs systems (system: f (import nixpkgs { inherit system; }) system);
    in
    {
      packages = forAllSystems (
        pkgs: _:
        let
          designnova = pkgs.callPackage ./nix/package.nix packageArgs;
        in
        {
          inherit designnova;
          default = designnova;
        }
      );

      # `nixpkgs.overlays = [ inputs.designnova.overlays.default ]` → `pkgs.designnova` everywhere.
      overlays.default = final: _prev: {
        designnova = final.callPackage ./nix/package.nix packageArgs;
      };

      apps = forAllSystems (
        _: system: {
          default = {
            type = "app";
            program = lib.getExe self.packages.${system}.designnova;
          };
        }
      );

      devShells = forAllSystems (
        pkgs: system:
        let
          designnova = self.packages.${system}.designnova;
        in
        {
          default = pkgs.mkShell (
            {
              # The package's own native inputs, so `cargo build` in the shell needs no extra setup.
              inputsFrom = [ designnova ];
              packages = with pkgs; [
                cargo
                rustc
                clippy
                rustfmt
                rust-analyzer
              ];
              # `cargo run` dlopens the Vulkan loader, libwayland and libxkbcommon like the packaged binary.
              LD_LIBRARY_PATH = lib.makeLibraryPath designnova.passthru.runtimeLibs;
              RUST_BACKTRACE = "1";
            }
            // lib.optionalAttrs (nova-fonts != null) {
              # Embedded fonts in `cargo run` too; build.rs reads this as NOVA_FONTS_DIR.
              NOVA_FONTS_DIR = toString nova-fonts;
            }
          );
        }
      );

      checks = forAllSystems (
        pkgs: system: {
          designnova = self.packages.${system}.designnova;

          # `nix fmt` formats the flake; this keeps it formatted.
          formatting =
            pkgs.runCommand "designnova-nix-formatting" { nativeBuildInputs = [ pkgs.nixfmt ]; }
              ''
                nixfmt --check ${./flake.nix} ${./nix}
                touch $out
              '';
        }
      );

      formatter = forAllSystems (pkgs: _: pkgs.nixfmt);
    };
}

{
  description = "Advent of Code solutions in Rust";

  nixConfig = {
    extra-substituters = [ "https://fenix.cachix.org" ];
    extra-trusted-public-keys = [
      "fenix.cachix.org-1:ecJhr+RdYEdcVgUkjruiYhjbBloIEGov7bos90cZi0Q="
    ];
  };

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

    crane.url = "github:ipetkov/crane";

    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    flake-utils.url = "github:numtide/flake-utils";

    advisory-db = {
      url = "github:rustsec/advisory-db";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      fenix,
      git-hooks,
      flake-utils,
      advisory-db,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};

        inherit (pkgs) lib;

        cargoToml = lib.importTOML ./Cargo.toml;

        # Latest stable from Rust's official builds, independent of the
        # nixpkgs release cycle. Used by the git hooks so they do not depend
        # on a toolchain being installed outside nix.
        toolchain = fenix.packages.${system}.stable.toolchain;

        craneLib = (crane.mkLib pkgs).overrideToolchain toolchain;

        # crane's cleanCargoSource keeps only Cargo files and .rs sources,
        # but src/template/commands/scaffold.rs pulls the scaffold templates
        # in with include_str!. Filter the tree ourselves: crane's source
        # filter, plus the two .txt templates, minus build/VCS directories.
        src = lib.cleanSourceWith {
          src = ./.;
          filter =
            path: type:
            let
              base = baseNameOf path;
            in
            !(builtins.elem base [
              ".git"
              ".direnv"
              ".pi"
              "target"
              "result"
            ])
            && (
              craneLib.filterCargoSources path type
              || lib.hasSuffix "/src/template.txt" path
              || lib.hasSuffix "/src/template_last_day.txt" path
            );
        };

        commonArgs = {
          inherit src;
          strictDeps = true;

          buildInputs = lib.optionals pkgs.stdenv.hostPlatform.isDarwin [
            pkgs.libiconv
          ];
        };

        # Build only the dependencies first so they are cached and reused.
        cargoArtifacts = craneLib.buildDepsOnly commonArgs;

        advent_of_code = craneLib.buildPackage (
          commonArgs
          // {
            inherit cargoArtifacts;
          }
        );

        preCommit = git-hooks.lib.${system}.run {
          src = self;
          package = pkgs.prek;
          hooks = {
            trim-trailing-whitespace.enable = true;
            end-of-file-fixer.enable = true;
            check-yaml.enable = true;
            mixed-line-endings = {
              enable = true;
              args = [ "--fix=lf" ];
            };
            gitlint = {
              enable = true;
              stages = [ "commit-msg" ];
            };
            cargo-check = {
              enable = true;
              package = toolchain;
            };
            clippy = {
              enable = true;
              settings.offline = false;
              packageOverrides = {
                cargo = toolchain;
                clippy = toolchain;
              };
            };
            rustfmt = {
              enable = true;
              packageOverrides = {
                cargo = toolchain;
                rustfmt = toolchain;
              };
            };
          };
        };
      in
      {
        checks = {
          inherit advent_of_code;

          advent_of_code-clippy = craneLib.cargoClippy (
            commonArgs
            // {
              inherit cargoArtifacts;
              cargoClippyExtraArgs = "--all-targets -- --deny warnings";
            }
          );

          advent_of_code-fmt = craneLib.cargoFmt {
            inherit src;
          };

          # Same invocation as .github/workflows/ci.yml (`cargo test`).
          advent_of_code-nextest = craneLib.cargoNextest (
            commonArgs
            // {
              inherit cargoArtifacts;
              partitions = 1;
              partitionType = "count";
              cargoNextestPartitionsExtraArgs = "--no-tests=pass";
            }
          );

          advent_of_code-audit = craneLib.cargoAudit {
            inherit src advisory-db;
          };
        };

        packages.default = advent_of_code;

        apps.default = flake-utils.lib.mkApp {
          drv = advent_of_code;
        }
        // {
          meta.description = cargoToml.package.name;
        };

        devShells.default = craneLib.devShell {
          # Inherit inputs from checks.
          checks = self.checks.${system};

          packages = [
            # `cargo read/download/solve` shell out to the `aoc` binary
            pkgs.aoc-cli
            pkgs.prek
          ]
          ++ preCommit.enabledPackages;

          shellHook = ''
            # Generates .pre-commit-config.yaml and installs hooks with prek
            ${preCommit.shellHook}
          '';
        };
      }
    );
}

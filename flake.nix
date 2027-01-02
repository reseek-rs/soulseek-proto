{
  description = "soulseek-proto, the Soulseek wire protocol as Rust types";

  inputs.devkit.url = "github:tetra-fox/devkit";

  outputs = {devkit, ...}: {
    devShells = devkit.lib.eachSystem devkit.lib.systems (pkgs: {
      default = pkgs.mkShell {
        packages = with pkgs; [
          (devkit.lib.toolchain pkgs ./rust-toolchain.toml)
          cargo-nextest
          just
          git
        ];

        env.RUST_BACKTRACE = "1";
      };

      msrv = pkgs.mkShell {packages = [(devkit.lib.msrv pkgs ./Cargo.toml)];};

      fuzz = pkgs.mkShell {
        packages = [
          (devkit.lib.nightly pkgs)
          pkgs.cargo-fuzz
          pkgs.just
        ];
      };
    });

    formatter = devkit.formatter;
  };
}

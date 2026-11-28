{
  description = "soulseek-proto, the Soulseek wire protocol as Rust types";

  inputs.ci.url = "github:tetra-fox/ci";

  outputs = {ci, ...}: {
    devShells = ci.lib.eachSystem ci.lib.systems (pkgs: {
      default = pkgs.mkShell {
        packages = with pkgs; [
          (ci.lib.toolchain pkgs ./rust-toolchain.toml)
          cargo-nextest
          just
          git
        ];

        env.RUST_BACKTRACE = "1";
      };

      msrv = pkgs.mkShell {packages = [(ci.lib.msrv pkgs ./Cargo.toml)];};

      fuzz = pkgs.mkShell {
        packages = [
          (ci.lib.nightly pkgs)
          pkgs.cargo-fuzz
          pkgs.just
        ];
      };
    });

    formatter = ci.formatter;
  };
}

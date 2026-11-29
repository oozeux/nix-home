{ pkgs, inputs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Launchers
    heroic
    lutris
    inputs.twintaillauncher.packages.${pkgs.stdenv.hostPlatform.system}.default

    # PrismLauncher
    (prismlauncher.override {
      jdks = [
        temurin-bin-25
        temurin-bin-21
        temurin-bin-17
        temurin-bin-8
      ];
    })

    # Retroarch
    (retroarch.withCores (cores: with cores; [
      genesis-plus-gx
      snes9x
      beetle-psx-hw
    ]))
  ];
}

{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Python
    ruff
    uv
    python3Packages.pip
    #python314Packages.pandas
    python314Packages.pip
    python314Packages.pyside6
    python3Packages.matplotlib
    (pkgs.python3.withPackages (ps: [ ps.matplotlib ]))

    # PHP
    php

    # Rust
    rustc
    rustfmt
    cargo
    clippy

    # C / C++
    gcc
    gnumake
    cmake
    pkg-config
    ninja

    # Qt / QML
    qt6.qttools
    qt6.qtbase
    qt6.qmake
    qt6.qtquick3d
    qt6.qtdeclarative

    # Java
    openjdk
    jdk17
    jdk21
    jdk25
  ];
}

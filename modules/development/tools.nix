{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Git / Nix
    git
    #gh
    nixd
    nixfmt
    nix-search-cli
    #lazygit

    # Editors / utilities
    vscodium-fhs
    vim
    curl
    wget
    #tree
    zenity

    # Libraries
    openssl
    libsecret
    bbe

    # Wayland
    wayland-protocols
    wayland.dev
    waylandpp
    wayland-utils
  ];
}

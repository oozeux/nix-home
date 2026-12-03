{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Browsers
    brave
    librewolf
    firefox
    # vivaldi

    # Browsers Theming
    pywalfox-native

    # brave-origin
  ];
}

{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # Browsers
    librewolf
    firefox
    vivaldi

    # Browsers Theming
    pywalfox-native

    # brave-origin
  ];
}

{ pkgs, ... }:

{
  environment.systemPackages = with pkgs; [
    # App store
    #bazaar

    # Bars / launchers / session controls
    #waybar
    #rofi
    #wlogout

    # Desktop utilities
    wlsunset
    libnotify
    networkmanagerapplet
  ];
}

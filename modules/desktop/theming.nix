{ pkgs, lib, ... }:

{
  # ─────────────────────────────────────────────
  # GTK / Cursor
  # ─────────────────────────────────────────────

  programs.dconf = {
    enable = true;
    profiles.user.databases = [
      {
        settings."org/gnome/desktop/interface" = {
          color-scheme = "prefer-dark";
          gtk-theme = "Adwaita-dark";
          cursor-theme = "Bibata-Modern-Classic";
          cursor-size = lib.gvariant.mkInt32 24;
        };
      }
    ];
  };

  environment.sessionVariables = {
    GTK_THEME = "Adwaita:dark";
    XCURSOR_THEME = "Bibata-Modern-Classic";
    XCURSOR_SIZE = "24";
  };

  # ─────────────────────────────────────────────
  # Packages
  # ─────────────────────────────────────────────

  environment.systemPackages = with pkgs; [
    # Themes
    gnome-themes-extra
    bibata-cursors
    matugen
    nwg-look

    # Icons
    #tela-icon-theme
    papirus-icon-theme
    #kdePackages.breeze-icons

    # Qt
    qt6Packages.qt6ct
    kdePackages.qt6ct
    kdePackages.breeze
    adwaita-qt6
    qt6Packages.qtstyleplugin-kvantum
  ];
}

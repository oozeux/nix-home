# { pkgs, ... }:

# {
#   security.polkit.enable = true;

#   environment.systemPackages = with pkgs; [
#     hyprpolkitagent
#   ];

#   security.polkit.extraConfig = ''
#     polkit.addRule(function(action, subject) {
#       if (!subject.isInGroup("wheel")) return;

#       var ids = [
#         "org.freedesktop.UPower.PowerProfiles.switch-profile",
#         "net.hadess.PowerProfiles.switch-profile",
#         "org.freedesktop.login1.reboot",
#         "org.freedesktop.login1.reboot-multiple-sessions",
#         "org.freedesktop.login1.power-off",
#         "org.freedesktop.login1.power-off-multiple-sessions",
#         "org.freedesktop.login1.suspend",
#         "org.freedesktop.login1.suspend-multiple-sessions",
#         "org.freedesktop.login1.hibernate",
#         "org.freedesktop.login1.hibernate-multiple-sessions"
#       ];

#       if (ids.indexOf(action.id) >= 0) return polkit.Result.YES;
#     });
#   '';
# }

{ pkgs, ... }:

{
  security.polkit.enable = true;

  environment.systemPackages = with pkgs; [
    polkit_gnome
  ];

  systemd.user.services.polkit-gnome-agent = {
    description = "Polkit GNOME authentication agent";
    wantedBy = [ "graphical-session.target" ];
    wants = [ "graphical-session.target" ];
    after = [ "graphical-session.target" ];
    serviceConfig = {
      ExecStart = "${pkgs.polkit_gnome}/libexec/polkit-gnome-authentication-agent-1";
      Restart = "on-failure";
      RestartSec = 1;
    };
  };

  security.polkit.extraConfig = ''
    polkit.addRule(function(action, subject) {
      if (!subject.isInGroup("wheel")) return;

      var ids = [
        "org.freedesktop.UPower.PowerProfiles.switch-profile",
        "net.hadess.PowerProfiles.switch-profile",
        "org.freedesktop.login1.reboot",
        "org.freedesktop.login1.reboot-multiple-sessions",
        "org.freedesktop.login1.power-off",
        "org.freedesktop.login1.power-off-multiple-sessions",
        "org.freedesktop.login1.suspend",
        "org.freedesktop.login1.suspend-multiple-sessions",
        "org.freedesktop.login1.hibernate",
        "org.freedesktop.login1.hibernate-multiple-sessions"
      ];

      if (ids.indexOf(action.id) >= 0) return polkit.Result.YES;
    });
  '';
}
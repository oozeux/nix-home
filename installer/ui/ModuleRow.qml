import QtQuick
import QtQuick.Layouts

SettingRow {
    id: root
    property var app
    property var mod: ({})

    label: mod.label
    hint: mod.desc + (mod.input !== "" ? " · requiere el input «" + mod.input + "» en flake.nix" : "")

    Badge { visible: root.mod.changed; text: "pendiente"; tone: "warn" }
    Badge { visible: !root.mod.available; text: "no disponible"; tone: "err" }
    Toggle {
        enabled: root.mod.available
        opacity: enabled ? 1 : 0.4
        checked: root.mod.on
        onToggled: value => root.app.setModule(root.mod.id, value)
    }
}

import QtQuick
import QtQuick.Layouts
import QtQuick.Controls

Item {
    id: root
    property var app

    readonly property var groups: [
        { id: "compositor", label: "Compositores", sub: "Hyprland y OozeLogin son la base y siempre están activos. Aquí añades otros compositores." },
        { id: "desktop", label: "Escritorio", sub: "" },
        { id: "services", label: "Servicios", sub: "" },
        { id: "development", label: "Desarrollo", sub: "" },
        { id: "gaming", label: "Juegos", sub: "" }
    ]
    readonly property var gpuOptions: [
        { id: "nvidia", label: "NVIDIA" },
        { id: "amd", label: "AMD" },
        { id: "none", label: "Ninguna" }
    ]

    readonly property var modeOptions: [
        { id: "switch", label: "Aplicar ahora" },
        { id: "boot", label: "Al arrancar" },
        { id: "test", label: "Probar" }
    ]
    readonly property bool versionOk: /^\d{2}\.(05|11)$/.test(newVersion.text.trim())
    readonly property bool versionNew: versionOk && newVersion.text.trim() !== root.app.release

    function inGroup(g) {
        return (root.app.modules ?? []).filter(m => m.group === g)
    }
    function known(g) {
        return root.groups.some(x => x.id === g)
    }
    function others() {
        return (root.app.modules ?? []).filter(m => !root.known(m.group))
    }

    Connections {
        target: root.app
        function onReleaseNextChanged() { newVersion.text = root.app.releaseNext }
    }

    Flickable {
        anchors.fill: parent
        contentWidth: width
        contentHeight: col.implicitHeight + 8
        clip: true
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar { }

        ColumnLayout {
            id: col
            width: parent.width - 12
            spacing: 16

            Section {
                title: "Tarjeta gráfica"
                subtitle: "Cambia el controlador usado por el sistema. Se aplica al reconstruir."
                SettingRow {
                    label: "GPU"
                    hint: "Detectada en la configuración actual"
                    Segmented {
                        options: root.gpuOptions
                        value: root.app.gpu
                        onPicked: id => root.app.setGpu(id)
                    }
                }
            }

            Repeater {
                model: root.groups
                delegate: Section {
                    id: sec
                    required property var modelData
                    readonly property var items: root.inGroup(modelData.id)
                    visible: items.length > 0
                    title: modelData.label
                    subtitle: modelData.sub
                    Repeater {
                        model: sec.items
                        delegate: ModuleRow { required property var modelData; mod: modelData; app: root.app }
                    }
                }
            }

            Section {
                id: rest
                readonly property var items: root.others()
                visible: items.length > 0
                title: "Otros"
                Repeater {
                    model: rest.items
                    delegate: ModuleRow { required property var modelData; mod: modelData; app: root.app }
                }
            }

            Text {
                Layout.fillWidth: true
                visible: (root.app.modules ?? []).length === 0
                text: "No hay módulos opcionales en este repositorio."
                color: Pal.textDim
                font.pixelSize: Pal.fs(12)
                horizontalAlignment: Text.AlignHCenter
            }
            Section {
                title: "Versión de NixOS"
                subtitle: "Cambia la versión de nixpkgs en flake.nix, actualiza flake.lock, valida y reconstruye. system.stateVersion no se modifica."
                SettingRow {
                    label: "Versión actual"
                    hint: "Canal de nixpkgs en flake.nix"
                    Badge { text: root.app.release !== "" ? root.app.release : "desconocida"; tone: "accent" }
                }
                SettingRow {
                    label: "Nueva versión"
                    hint: root.app.releaseNext !== "" ? "Formato AA.05 o AA.11. Siguiente: " + root.app.releaseNext : "Formato AA.05 o AA.11"
                    Field {
                        id: newVersion
                        Layout.preferredWidth: 130
                        mono: true
                        placeholder: "26.11"
                        onAccepted: if (root.versionNew) upgradeBtn.clicked()
                        Component.onCompleted: text = root.app.releaseNext
                    }
                }
                SettingRow {
                    label: "Reconstruir"
                    hint: "Para un cambio de versión suele convenir «Al arrancar»"
                    Segmented {
                        options: root.modeOptions
                        value: root.app.applyMode
                        onPicked: id => root.app.applyMode = id
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    Item { Layout.fillWidth: true }
                    Btn {
                        id: upgradeBtn
                        kind: "primary"
                        icon: "⟳"
                        label: "Cambiar a " + newVersion.text.trim() + " y reconstruir"
                        enabled: root.versionNew && !root.app.runner.running
                        onClicked: root.app.upgradeRelease(newVersion.text.trim(), root.app.applyMode)
                    }
                }
            }
            Item { Layout.preferredHeight: 8 }
        }
    }
}

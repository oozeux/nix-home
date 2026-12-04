import Quickshell
import Quickshell.Io
import QtQuick
import QtQuick.Layouts

FloatingWindow {
    id: win
    title: "Nix Home · Instalador"
    implicitWidth: 1260
    implicitHeight: 820
    color: "transparent"

    property int tab: 0
    property string repo: ""
    property string host: "nixos"
    property string channel: Quickshell.env("NIXHOME_CHANNEL") ?? ""
    property bool repoReady: false
    property var changed: []
    property var pending: []
    property var pendingMap: ({})
    property string fingerprint: ""
    property bool bootPending: false
    property string validatedFp: ""
    property string testedFp: ""
    property string runKind: ""
    property string runFp: ""
    property string failedAt: ""
    property bool gateOk: false
    property string applyMode: "switch"
    property string resultKind: ""
    property string resultText: ""
    property var modules: []
    property string gpu: "none"
    property string release: ""
    property string releaseNext: ""
    property string pendingRelease: ""
    property string pendingReleaseMode: "switch"
    property var targets: []
    property var inConfig: ({})
    property var allFiles: []
    property var categories: []
    property string diffText: ""
    property string toastText: ""
    property bool toastOk: true
    property string pendingStep: ""
    property string pendingAttr: ""
    property bool ready: false
    property bool ddOpen: false

    readonly property string stage: pending.length === 0 ? "clean"
        : (testedFp !== "" && testedFp === fingerprint ? "tested"
        : (validatedFp !== "" && validatedFp === fingerprint ? "validated" : "pending"))

    readonly property var tabInfo: [
        { title: "Buscar y explorar paquetes", sub: "Encuentra, prueba sin instalar y añade aplicaciones desde Nixpkgs" },
        { title: "Módulos y compositores", sub: "Activa o desactiva compositores, servicios y la GPU sin tocar archivos" },
        { title: "Revisar y aplicar", sub: "Valida, prueba y aplica tus cambios paso a paso, con la salida en vivo" },
        { title: "Editor", sub: "Edita cualquier archivo .nix del repositorio" },
        { title: "Ajustes", sub: "Paletas de colores, formas, texto y ventana" }
    ]
    readonly property string toggleCmd: (win.repo !== "" ? shortPath(win.repo) + "/installer" : "~/nix-home/installer") + "/toggle.sh"

    // /home/usuario/nix-home → ~/nix-home
    function shortPath(p) {
        const h = Quickshell.env("HOME") ?? ""
        return (h !== "" && p.indexOf(h) === 0) ? "~" + p.slice(h.length) : p
    }

    readonly property alias backend: backend
    readonly property alias runner: runner

    function toast(msg, ok) {
        win.toastText = msg
        win.toastOk = ok !== false
        toastTimer.restart()
    }

    function refresh() {
        backend.call("status", [], res => {
            if (!res.ok) { win.toast(res.error, false); return }
            win.repo = res.data.repo
            backend.repo = res.data.repo
            win.host = res.data.host
            if (win.channel === "" && res.data.channel !== "") win.channel = res.data.channel
            win.changed = res.data.changed
            const pend = res.data.pending ?? []
            win.pending = pend
            win.fingerprint = res.data.fingerprint ?? ""
            win.bootPending = res.data.bootPending ?? false
            const pm = {}
            for (const p of pend) pm[p.attr] = p.action
            win.pendingMap = pm
            win.repoReady = true
            backend.call("targets", [], t => {
                if (!t.ok) { win.toast(t.error, false); return }
                const map = {}
                for (const f of t.data) for (const p of f.packages) {
                    if (!map[p.attr]) map[p.attr] = []
                    if (map[p.attr].indexOf(f.file) < 0) map[p.attr].push(f.file)
                }
                win.inConfig = map
                win.targets = t.data
            })
            backend.call("modules", [], m => { if (m.ok) win.modules = m.data })
            backend.call("gpu", [], g => { if (g.ok) win.gpu = g.data.gpu })
            backend.call("release", [], r => { if (r.ok) { win.release = r.data.release; win.releaseNext = r.data.next } })
            backend.call("files", [], f => { if (f.ok) win.allFiles = f.data })
            backend.call("diff", [], d => { if (d.ok) win.diffText = d.data })
        })
    }

    function expandPath(p) {
        const h = Quickshell.env("HOME") ?? ""
        const q = p.trim()
        if (q === "~") return h
        return q.indexOf("~/") === 0 ? h + q.slice(1) : q
    }

    function setRepo(path) {
        if (runner.running) { win.toast("Hay un comando en ejecución: espera a que termine.", false); return }
        const prev = backend.repo
        const next = win.expandPath(path)
        backend.repo = next
        backend.call("status", [], res => {
            if (!res.ok) { backend.repo = prev; win.toast(res.error, false); return }
            Pal.repoPath = next
            win.validatedFp = ""
            win.testedFp = ""
            win.resetResult()
            win.refresh()
            win.toast("Carpeta de configuración: " + win.shortPath(res.data.repo))
        })
    }

    function resetResult() {
        win.resultKind = ""
        win.resultText = ""
        win.failedAt = ""
    }

    function addPackage(attr, file) {
        win.resetResult()
        backend.call("add", [file, attr], res => {
            if (res.ok) win.toast("＋ " + attr + " → " + file)
            else win.toast(res.error, false)
            win.refresh()
        })
    }

    function removePackage(attr, file) {
        win.resetResult()
        backend.call("remove", [file, attr], res => {
            if (res.ok) win.toast("− " + attr + " ← " + file)
            else win.toast(res.error, false)
            win.refresh()
        })
    }

    function setModule(id, on) {
        win.resetResult()
        backend.call("module-set", [id, on ? "on" : "off"], res => {
            if (res.ok) win.toast((on ? "＋ " : "− ") + "módulo " + id)
            else win.toast(res.error, false)
            win.refresh()
        })
    }

    function setGpu(id) {
        win.resetResult()
        backend.call("gpu-set", [id], res => {
            if (res.ok) win.toast("GPU: " + id)
            else win.toast(res.error, false)
            win.refresh()
        })
    }

    function setRelease(version) {
        win.resetResult()
        backend.call("release-set", [version], res => {
            if (res.ok) win.toast("NixOS: " + version)
            else win.toast(res.error, false)
            win.refresh()
        })
    }

    function upgradeRelease(version, mode) {
        if (!win.repoReady) { win.toast("Repositorio no detectado todavía.", false); return }
        if (runner.running) { win.toast("Ya hay un comando en ejecución.", false); return }
        if (runner.sudoPassword === "") {
            win.pendingStep = "release"
            win.pendingRelease = version
            win.pendingReleaseMode = mode
            pwDialog.open()
            return
        }
        win.resetResult()
        backend.call("release-set", [version], res => {
            if (!res.ok) { win.toast(res.error, false); return }
            const script = 'nix flake update "$INPUT" --flake "$REPO" || { echo "##NH:invalid"; exit 1; }\n' + win.stepScript(mode)
            const title = "Cambiar a NixOS " + version + " y reconstruir (" + mode + ")"
            if (win.launch(mode, title, script, { "STEP": mode, "INPUT": res.data.input })) win.showOutput()
            win.refresh()
        })
    }

    function undoPending(p) {
        if (p.kind === "release") win.setRelease(p.id)
        else if (p.kind === "module") win.setModule(p.id, p.action !== "add")
        else if (p.kind === "gpu") win.setGpu(p.id)
        else if (p.action === "add") win.removePackage(p.attr, p.file)
        else win.addPackage(p.attr, p.file)
    }

    function revertAll() {
        win.resetResult()
        backend.call("revert", [], res => {
            if (res.ok) win.toast("Cambios deshechos (" + res.data.length + " archivo(s))")
            else win.toast(res.error, false)
            win.refresh()
        })
    }

    function openFile(rel, line) {
        win.tab = 3
        Qt.callLater(() => editor.open(rel, line))
    }

    function showOutput() {
        win.tab = 2
        changes.view = "log"
    }

    function openDropdown(src, model, value, openUp, cb) {
        const p = src.mapToItem(overlay, 0, 0)
        dd.items = model
        dd.value = value
        dd.cb = cb
        dd.srcX = p.x
        dd.srcY = p.y
        dd.srcW = src.width
        dd.srcH = src.height
        dd.up = openUp
        win.ddOpen = true
    }
    function closeDropdown() { win.ddOpen = false }

    function copyText(t, msg) {
        Quickshell.execDetached(["sh", "-c", 'printf %s "$1" | wl-copy', "sh", t])
        win.toast(msg ?? "Copiado")
    }

    // Cierra el instalador (el proceso de quickshell termina del todo).
    function requestClose(force) {
        if (runner.running && !force) {
            win.toast("Hay un comando en ejecución: detenlo o espera a que termine.", false)
            return "busy"
        }
        Qt.quit()
        return "closed"
    }

    function copyOutput() {
        let t = ""
        for (let i = 0; i < runner.lines.count; i++) t += runner.lines.get(i).text + "\n"
        Quickshell.execDetached(["sh", "-c", 'printf %s "$1" | wl-copy', "sh", t])
        win.toast("Salida copiada")
    }

    readonly property string dryCmd: 'nixos-rebuild dry-build --flake "$REPO#$HOST" --show-trace'
    readonly property var stepTitles: ({
        "validate": "Validar (dry-build)",
        "test": "Validar y probar (test)",
        "switch": "Validar y aplicar (switch)",
        "boot": "Validar y aplicar al arrancar (boot)"
    })

    function stepScript(id) {
        const gate = win.dryCmd + ' || { echo "##NH:invalid"; exit 1; }\necho "##NH:validated"'
        if (id === "validate") return gate
        return gate + '\nsudo -A nixos-rebuild ' + id + ' --flake "$REPO#$HOST" --show-trace || { echo "##NH:failed"; exit 1; }'
    }

    function launch(kind, title, script, env) {
        if (runner.running) { win.toast("Ya hay un comando en ejecución.", false); return false }
        win.runKind = kind
        win.runFp = win.fingerprint
        win.gateOk = false
        win.resetResult()
        return runner.start(title, script, env ?? ({}))
    }

    function runStep(id) {
        if (!win.repoReady) { win.toast("Repositorio no detectado todavía.", false); return }
        if (win.stepTitles[id] === undefined) return
        if (id !== "validate" && runner.sudoPassword === "") { win.pendingStep = id; pwDialog.open(); return }
        win.launch(id, win.stepTitles[id], win.stepScript(id), { "STEP": id })
    }

    function rebootNow() {
        if (runner.sudoPassword === "") { win.pendingStep = "reboot"; pwDialog.open(); return }
        win.launch("reboot", "Reiniciar", "sudo -A systemctl reboot", ({}))
    }

    function tryPackage(attr) {
        if (!win.repoReady) { win.toast("Repositorio no detectado todavía.", false); return }
        const script = [
            'PKG="$REPO#nixosConfigurations.$HOST.pkgs.$ATTR"',
            'echo "Descargando $ATTR solo para probarlo (no se instala)…"',
            'nix build "$PKG" --no-link --show-trace || { echo "##NH:failed"; exit 1; }',
            'PROG=$(nix eval --raw "$PKG.meta.mainProgram" 2>/dev/null) || PROG="${ATTR##*.}"',
            'echo "Abriendo $PROG…"',
            'setsid nohup nix shell "$PKG" -c "$PROG" >/dev/null 2>&1 &'
        ].join("\n")
        if (win.launch("try", "Probar " + attr + " (sin instalar)", script, { "ATTR": attr }))
            win.toast("Preparando " + attr + "… se abrirá solo cuando esté listo")
    }

    function copyTryCommand(attr) {
        win.copyText("nix shell \"" + win.repo + "#nixosConfigurations." + win.host + ".pkgs." + attr + "\"", "Comando copiado")
    }

    function onRunFinished(code) {
        const k = win.runKind
        if (k === "validate") {
            win.failedAt = code === 0 ? "" : "validate"
            win.resultKind = code === 0 ? "ok" : "err"
            win.resultText = code === 0 ? "La configuración es válida. Todavía no se aplicó nada."
                : "La validación encontró errores. No se aplicó nada: corrige el error y vuelve a intentarlo."
        } else if (k === "test" || k === "switch" || k === "boot") {
            if (code === 0) {
                win.failedAt = ""
                if (k === "test") {
                    win.testedFp = win.runFp
                    win.resultKind = "info"
                    win.resultText = "Probado: los cambios están activos solo hasta que reinicies. Aplícalos para conservarlos."
                } else {
                    win.resultKind = k === "switch" ? "ok" : "info"
                    win.resultText = k === "switch" ? "Listo: los cambios ya están aplicados y se conservarán al reiniciar."
                        : "Listo: los cambios se activarán en el próximo arranque. El sistema actual no cambió."
                    backend.call("accept", [], r => { win.validatedFp = ""; win.testedFp = ""; win.refresh() })
                }
            } else if (!win.gateOk) {
                win.failedAt = "validate"
                win.resultKind = "err"
                win.resultText = "La validación encontró errores. No se aplicó nada: corrige el error y vuelve a intentarlo."
            } else {
                win.failedAt = "apply"
                win.resultKind = "err"
                const badPw = runner.outputMatches(/incorrect password|try again|no password|contraseña incorrecta|sorry/i)
                if (badPw) runner.sudoPassword = ""
                win.resultText = badPw ? "La contraseña no es correcta. Vuelve a intentarlo."
                    : "La validación pasó, pero falló al aplicar. Revisa la salida."
            }
        } else if (k === "try") {
            win.resultKind = code === 0 ? "ok" : "err"
            win.resultText = code === 0 ? "Se abrió para probarlo. No quedó nada instalado: al cerrarlo desaparece."
                : "No se pudo preparar el paquete para probarlo. Revisa la salida."
        }
        win.refresh()
    }

    function runFree(cmd) {
        if (win.launch("free", cmd, cmd, ({}))) win.showOutput()
    }

    Binding { target: Pal; property: "autoCompact"; value: win.width < 900 }

    Backend { id: backend }

    Runner {
        id: runner
        cwd: win.repo
        repo: win.repo
        host: win.host
        onFinished: (code, title) => win.onRunFinished(code)
        onPhase: name => { if (name === "validated") { win.gateOk = true; win.validatedFp = win.runFp } }
    }

    FileView {
        path: Quickshell.shellPath("../catalog/categories.json")
        blockLoading: true
        onLoaded: { try { win.categories = JSON.parse(text()) } catch (e) { win.categories = [] } }
    }

    Component.onCompleted: {
        if (Pal.repoPath !== "") backend.repo = Pal.repoPath
        win.refresh()
        readyTimer.start()
    }
    Timer { id: readyTimer; interval: 1500; onTriggered: win.ready = true }

    // Si cierras la ventana con el gestor de ventanas, el proceso también se apaga.
    onVisibleChanged: if (!win.visible && win.ready) Qt.quit()

    IpcHandler {
        target: "installer"
        function close(): string { return win.requestClose(false) }
        function quit(): string { return win.requestClose(true) }
    }

    Timer { id: toastTimer; interval: 4200; onTriggered: win.toastText = "" }

    Shortcut { sequence: "Ctrl+1"; onActivated: win.tab = 0 }
    Shortcut { sequence: "Ctrl+2"; onActivated: win.tab = 1 }
    Shortcut { sequence: "Ctrl+3"; onActivated: win.tab = 2 }
    Shortcut { sequence: "Ctrl+4"; onActivated: win.tab = 3 }
    Shortcut { sequence: "Ctrl+5"; onActivated: win.tab = 4 }
    Shortcut { sequence: "Ctrl+Q"; onActivated: win.requestClose(false) }

    Item {
        anchors.fill: parent

        RowLayout {
            anchors.fill: parent
            spacing: 0

            // ───────────── Barra lateral ─────────────
            Rectangle {
                id: side
                property real sideW: Pal.compact ? 78 : 232
                Behavior on sideW { NumberAnimation { duration: Pal.anim; easing.type: Easing.OutCubic } }
                Layout.preferredWidth: Math.round(side.sideW)
                Layout.fillHeight: true
                color: Pal.panel
                topLeftRadius: Pal.winRadius
                bottomLeftRadius: Pal.winRadius
                clip: true

                Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: Pal.border }

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 15
                    anchors.rightMargin: 16
                    spacing: 6

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.topMargin: 4
                        spacing: 12
                        Rectangle {
                            Layout.preferredWidth: 46
                            Layout.preferredHeight: 46
                            radius: Pal.rLg
                            gradient: Gradient {
                                orientation: Gradient.Vertical
                                GradientStop { position: 0.0; color: Pal.accentHi }
                                GradientStop { position: 1.0; color: Pal.accent }
                            }
                            Text { anchors.centerIn: parent; text: "❄"; color: Pal.onAccent; font.pixelSize: Pal.fs(22) }
                        }
                        ColumnLayout {
                            visible: !Pal.compact
                            Layout.fillWidth: true
                            spacing: 1
                            Text { text: "Nix Home"; color: Pal.text; font.pixelSize: Pal.fs(17); font.bold: true }
                            Text { text: "INSTALADOR"; color: Pal.textFaint; font.pixelSize: Pal.fs(9); font.letterSpacing: 1.6 }
                        }
                    }

                    Item { Layout.preferredHeight: 16 }

                    NavItem { app: win; tabIndex: 0; name: "Paquetes"; icon: "⌕" }
                    NavItem { app: win; tabIndex: 1; name: "Módulos"; icon: "◫" }
                    NavItem { app: win; tabIndex: 2; name: "Cambios"; icon: "±" }
                    NavItem { app: win; tabIndex: 3; name: "Editor"; icon: "✎" }

                    Item { Layout.fillHeight: true }

                    NavItem { app: win; tabIndex: 4; name: "Ajustes"; icon: "⚙" }

                    Rectangle { Layout.fillWidth: true; Layout.topMargin: 6; Layout.bottomMargin: 6; height: 1; color: Pal.border }

                    ColumnLayout {
                        visible: !Pal.compact
                        Layout.fillWidth: true
                        spacing: 3
                        Text { text: "host · " + win.host; color: Pal.textDim; font.pixelSize: Pal.fs(11) }
                        Text {
                            Layout.fillWidth: true
                            text: win.repo !== "" ? win.shortPath(win.repo) : "buscando repositorio…"
                            color: Pal.textFaint
                            font.pixelSize: Pal.fs(10)
                            elide: Text.ElideMiddle
                        }
                    }

                    RowLayout {
                        Layout.fillWidth: true
                        Layout.topMargin: 4
                        spacing: 8
                        Btn {
                            Layout.fillWidth: true
                            small: true
                            icon: Pal.compact ? "»" : "«"
                            label: Pal.compact ? "" : "Contraer"
                            onClicked: Pal.compactSidebar = !Pal.compactSidebar
                        }
                        Btn {
                            Layout.fillWidth: !Pal.compact
                            visible: !Pal.compact
                            small: true
                            kind: "danger"
                            icon: "⏻"
                            label: "Cerrar"
                            onClicked: win.requestClose(false)
                        }
                    }
                    Btn {
                        visible: Pal.compact
                        Layout.fillWidth: true
                        small: true
                        kind: "danger"
                        icon: "⏻"
                        onClicked: win.requestClose(false)
                    }
                }
            }

            // ───────────── Contenido ─────────────
            Rectangle {
                id: main
                Layout.fillWidth: true
                Layout.fillHeight: true
                color: Pal.bg
                topRightRadius: Pal.winRadius
                bottomRightRadius: Pal.winRadius

                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: win.width < 700 ? 14 : 26
                    anchors.topMargin: win.width < 700 ? 14 : 22
                    spacing: 18

                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10
                        ColumnLayout {
                            Layout.fillWidth: true
                            Layout.minimumWidth: 0
                            spacing: 2
                            Text {
                                Layout.fillWidth: true
                                elide: Text.ElideRight
                                text: win.tabInfo[win.tab].title
                                color: Pal.text
                                font.pixelSize: Pal.fs(win.width < 700 ? 20 : 24)
                                font.bold: true
                            }
                            Text {
                                Layout.fillWidth: true
                                visible: win.height > 520
                                elide: Text.ElideRight
                                text: win.tabInfo[win.tab].sub
                                color: Pal.textDim
                                font.pixelSize: Pal.fs(12)
                            }
                        }
                        Badge { visible: win.width > 1020; text: "host  " + win.host; tone: "dim" }
                        Badge { visible: win.width > 1020 && win.channel !== ""; text: "nixpkgs  " + win.channel; tone: "accent" }
                        Badge { visible: win.width > 800 && win.pending.length > 0; text: win.pending.length + " sin aplicar"; tone: "warn" }
                        Badge { visible: win.width > 800 && win.pending.length === 0 && win.bootPending; text: "reinicio pendiente"; tone: "accent" }
                    }

                    Item {
                        Layout.fillWidth: true
                        Layout.fillHeight: true

                        SearchPage { anchors.fill: parent; app: win; visible: win.tab === 0 }
                        ModulesPage { anchors.fill: parent; app: win; visible: win.tab === 1 }
                        ChangesPage { id: changes; anchors.fill: parent; app: win; visible: win.tab === 2 }
                        EditorPage { id: editor; anchors.fill: parent; app: win; visible: win.tab === 3 }
                        SettingsPage { anchors.fill: parent; app: win; visible: win.tab === 4 }
                    }
                }

                // Aviso flotante
                Rectangle {
                    visible: win.toastText !== ""
                    anchors.horizontalCenter: parent.horizontalCenter
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: 104
                    z: 90
                    height: 42
                    width: Math.min(parent.width - 60, toastLabel.implicitWidth + 58)
                    radius: Pal.rLg
                    color: Pal.raised
                    border.color: win.toastOk ? Pal.alpha(Pal.ok, 0.6) : Pal.alpha(Pal.err, 0.6)
                    Rectangle {
                        anchors.left: parent.left
                        anchors.leftMargin: 16
                        anchors.verticalCenter: parent.verticalCenter
                        width: 8; height: 8; radius: 4
                        color: win.toastOk ? Pal.ok : Pal.err
                    }
                    Text {
                        id: toastLabel
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 34
                        anchors.right: parent.right
                        anchors.rightMargin: 16
                        elide: Text.ElideRight
                        text: win.toastText
                        color: Pal.text
                        font.pixelSize: Pal.fs(12)
                    }
                }

                // Contraseña de sudo
                Rectangle {
                    id: pwDialog
                    visible: false
                    anchors.fill: parent
                    z: 100
                    color: Pal.alpha(Qt.rgba(0, 0, 0, 1), 0.62)
                    topRightRadius: Pal.winRadius
                    bottomRightRadius: Pal.winRadius

                    function open() { visible = true; pw.text = ""; pw.focusInput() }
                    function close() { visible = false }

                    MouseArea { anchors.fill: parent }

                    Rectangle {
                        anchors.centerIn: parent
                        width: Math.min(440, pwDialog.width - 32)
                        height: pwCol.implicitHeight + 48
                        radius: Pal.rLg + 4
                        color: Pal.raised
                        border.color: Pal.alpha(Pal.accent, 0.7)

                        ColumnLayout {
                            id: pwCol
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.top: parent.top
                            anchors.margins: 24
                            spacing: 12
                            RowLayout {
                                spacing: 10
                                Rectangle {
                                    width: 34; height: 34; radius: Pal.rMd; color: Pal.accentSoft
                                    Text { anchors.centerIn: parent; text: "🔑"; font.pixelSize: Pal.fs(16) }
                                }
                                Text { text: "Contraseña de sudo"; color: Pal.text; font.pixelSize: Pal.fs(16); font.bold: true }
                            }
                            Text {
                                Layout.fillWidth: true
                                wrapMode: Text.WordWrap
                                text: "Hace falta para activar la configuración (nixos-rebuild test, switch o boot). Se guarda solo en memoria mientras esta ventana siga abierta."
                                color: Pal.textDim
                                font.pixelSize: Pal.fs(11)
                            }
                            Field {
                                id: pw
                                Layout.fillWidth: true
                                password: true
                                placeholder: "contraseña"
                                onAccepted: okBtn.clicked()
                            }
                            RowLayout {
                                Layout.fillWidth: true
                                Item { Layout.fillWidth: true }
                                Btn { label: "Cancelar"; onClicked: { win.pendingStep = ""; pwDialog.close() } }
                                Btn {
                                    id: okBtn
                                    label: "Continuar"
                                    kind: "primary"
                                    onClicked: {
                                        if (pw.text === "") return
                                        runner.sudoPassword = pw.text
                                        pw.text = ""
                                        pwDialog.close()
                                        const s = win.pendingStep
                                        win.pendingStep = ""
                                        if (s === "reboot") win.rebootNow()
                                        else if (s === "release") win.upgradeRelease(win.pendingRelease, win.pendingReleaseMode)
                                        else if (s !== "") win.runStep(s)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Capa superior: menús desplegables (reciben los clics por encima de todo)
        Item {
            id: overlay
            anchors.fill: parent
            z: 300

            MouseArea {
                anchors.fill: parent
                visible: win.ddOpen
                onClicked: win.closeDropdown()
            }

            Rectangle {
                id: dd
                property var items: []
                property string value: ""
                property var cb
                property real srcX: 0
                property real srcY: 0
                property real srcW: 200
                property real srcH: 38
                property bool up: true

                visible: win.ddOpen
                width: srcW
                height: Math.min(300, Math.max(ddView.contentHeight, 34) + 10)
                x: Math.max(8, Math.min(srcX, overlay.width - width - 8))
                y: up ? Math.max(8, srcY - height - 6) : Math.min(srcY + srcH + 6, overlay.height - height - 8)
                radius: Pal.rMd
                color: Pal.raised
                border.color: Pal.accent

                MouseArea { anchors.fill: parent }

                Text {
                    anchors.centerIn: parent
                    visible: ddView.count === 0
                    text: "Sin archivos con listas de paquetes"
                    color: Pal.textFaint
                    font.pixelSize: Pal.fs(11)
                }

                ListView {
                    id: ddView
                    anchors.fill: parent
                    anchors.margins: 5
                    clip: true
                    model: dd.items
                    boundsBehavior: Flickable.StopAtBounds
                    delegate: Rectangle {
                        required property var modelData
                        width: ddView.width
                        height: 32
                        radius: Pal.rSm
                        color: ddm.containsMouse ? Pal.accentSoft : "transparent"
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            anchors.left: parent.left
                            anchors.leftMargin: 10
                            anchors.right: parent.right
                            anchors.rightMargin: 10
                            elide: Text.ElideMiddle
                            text: modelData
                            color: modelData === dd.value ? Pal.accentText : Pal.text
                            font.pixelSize: Pal.fs(12)
                            font.bold: modelData === dd.value
                        }
                        MouseArea {
                            id: ddm
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: {
                                const f = dd.cb
                                win.closeDropdown()
                                if (f) f(modelData)
                            }
                        }
                    }
                }
            }
        }
    }
}

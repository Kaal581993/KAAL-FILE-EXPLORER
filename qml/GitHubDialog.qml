import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: dlg
    title: qsTr("GitHub Auto Sign-In, Git Sync & Repository Operations")
    modal: true
    width: 900
    height: 670
    anchors.centerIn: parent

    property var theme
    property var authState: ({
        signed_in: false,
        username: "",
        display_name: "",
        auth_source: "none",
        has_gh_cli: false,
        has_git: false,
        git_user_name: "",
        git_user_email: "",
        ssh_keys: [],
        public_repos: 0,
        scopes: "",
        message: ""
    })
    property var repoStatus: ({
        is_repo: false,
        repo_root: "",
        branch: "",
        remote_name: "",
        remote_url: "",
        github_slug: "",
        ahead: 0,
        behind: 0,
        changed_files: [],
        branches: [],
        recent_commits: []
    })
    property var reposList: []
    property var repoDetails: ({ slug: "", releases: [], workflow_runs: [], issues: [], error: "" })
    property bool showTokenBox: false
    property string selectedPathsText: ""
    property string logOutput: qsTr("Auto-detecting GitHub CLI, Git config, SSH keys & saved credentials...")

    onOpened: {
        refreshAuth(true)
        refreshCurrentRepo()
    }

    function appendLog(msg) {
        if (!msg || msg.length === 0) return
        dlg.logOutput = msg + "\n\n" + dlg.logOutput
    }

    function refreshAuth(onlineVerify) {
        try {
            var raw = appBridge.github_auto_sign_in()
            authState = JSON.parse(raw)
            if (authState.message) {
                logOutput = authState.message
            }
            if (authState.signed_in && reposList.length === 0) {
                refreshReposList()
            }
        } catch (e) {
            logOutput = "Auth parse error: " + e
        }
    }

    function refreshCurrentRepo() {
        try {
            repoStatus = JSON.parse(appBridge.github_inspect_repo(appBridge.current_path))
            if (repoStatus.github_slug && repoStatus.github_slug.length > 0) {
                slugInput.text = repoStatus.github_slug
            }
        } catch (e) {
            repoStatus = ({ is_repo: false, changed_files: [], branches: [], recent_commits: [] })
        }
    }

    function refreshReposList() {
        try {
            reposList = JSON.parse(appBridge.github_list_repos(repoSearchInput.text))
        } catch (e) {
            reposList = []
        }
    }

    function refreshRepoDetails(slug) {
        var target = (slug || slugInput.text || "").trim()
        if (target.length === 0) return
        slugInput.text = target
        try {
            repoDetails = JSON.parse(appBridge.github_repo_details(target))
        } catch (e) {
            repoDetails = ({ slug: target, releases: [], workflow_runs: [], issues: [], error: String(e) })
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 8

        // Auto GitHub Sign-In Header Banner
        Rectangle {
            Layout.fillWidth: true
            Layout.preferredHeight: showTokenBox ? 112 : 68
            radius: 8
            color: theme ? theme.sidebarColor : "#1b2029"
            border.color: authState.signed_in ? "#22c55e" : (theme ? theme.borderColor : "#353945")

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 10
                spacing: 6

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10

                    Rectangle {
                        width: 38
                        height: 38
                        radius: 19
                        color: authState.signed_in ? "#0e8a7d" : "#374151"
                        Label {
                            anchors.centerIn: parent
                            text: authState.signed_in && authState.username.length > 0
                                ? authState.username.slice(0, 2).toUpperCase()
                                : "GH"
                            color: "#ffffff"
                            font.bold: true
                            font.pixelSize: 13
                        }
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2

                        RowLayout {
                            spacing: 6
                            Label {
                                text: authState.signed_in
                                    ? ("@" + (authState.username || "github-user") + (authState.display_name ? (" — " + authState.display_name) : ""))
                                    : qsTr("GitHub Not Signed In")
                                font.bold: true
                                font.pixelSize: 13
                                color: theme ? theme.textPrimaryColor : "#f1f5f9"
                            }
                            Rectangle {
                                visible: authState.signed_in
                                color: "#14532d"
                                radius: 4
                                implicitWidth: srcLbl.implicitWidth + 10
                                implicitHeight: 18
                                Label {
                                    id: srcLbl
                                    anchors.centerIn: parent
                                    text: "AUTO: " + (authState.auth_source || "gh")
                                    font.pixelSize: 10
                                    font.bold: true
                                    color: "#86efac"
                                }
                            }
                        }

                        Label {
                            text: qsTr("Git: %1 <%2>  •  gh CLI: %3  •  SSH keys: %4")
                                .arg(authState.git_user_name || qsTr("unset"))
                                .arg(authState.git_user_email || qsTr("unset"))
                                .arg(authState.has_gh_cli ? qsTr("ready") : qsTr("missing"))
                                .arg(authState.ssh_keys ? authState.ssh_keys.length : 0)
                            font.pixelSize: 11
                            color: theme ? theme.textSecondaryColor : "#94a3b8"
                            elide: Text.ElideRight
                            Layout.fillWidth: true
                        }
                    }

                    Button {
                        text: qsTr("Auto-Detect Sign-In")
                        highlighted: !authState.signed_in
                        onClicked: {
                            dlg.refreshAuth(true)
                            dlg.refreshReposList()
                        }
                    }
                    Button {
                        text: qsTr("Browser OAuth")
                        onClicked: {
                            var msg = appBridge.github_sign_in_web()
                            dlg.appendLog(msg)
                        }
                    }
                    Button {
                        text: dlg.showTokenBox ? qsTr("Hide Token") : qsTr("Token Sign-In")
                        onClicked: dlg.showTokenBox = !dlg.showTokenBox
                    }
                    Button {
                        visible: authState.signed_in
                        text: qsTr("Sign Out")
                        onClicked: {
                            try {
                                authState = JSON.parse(appBridge.github_sign_out())
                                dlg.appendLog(authState.message)
                            } catch (e) {}
                        }
                    }
                }

                RowLayout {
                    visible: dlg.showTokenBox
                    Layout.fillWidth: true
                    spacing: 6
                    TextField {
                        id: tokenField
                        Layout.fillWidth: true
                        echoMode: TextInput.Password
                        placeholderText: qsTr("Paste GitHub Personal Access Token (ghp_... / github_pat_...)")
                    }
                    Button {
                        text: qsTr("Save & Sign In")
                        highlighted: true
                        onClicked: {
                            try {
                                authState = JSON.parse(appBridge.github_sign_in_token(tokenField.text))
                                dlg.appendLog(authState.message)
                                if (authState.signed_in) {
                                    tokenField.text = ""
                                    dlg.showTokenBox = false
                                    dlg.refreshReposList()
                                }
                            } catch (e) {}
                        }
                    }
                }
            }
        }

        TabBar {
            id: mainTabs
            Layout.fillWidth: true
            TabButton { text: qsTr("Current Folder Git & Sync") }
            TabButton { text: qsTr("Repositories & Clone") }
            TabButton { text: qsTr("Releases, CI & Issues") }
            TabButton { text: qsTr("GitHub Log") }
        }

        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: mainTabs.currentIndex

            // TAB 0: Current Folder Git Operations + Create Repo
            ColumnLayout {
                spacing: 8

                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 46
                    radius: 6
                    color: theme ? theme.surfaceColor : "#202531"
                    border.color: theme ? theme.borderColor : "#353945"

                    RowLayout {
                        anchors.fill: parent
                        anchors.margins: 8
                        spacing: 8

                        Label {
                            text: repoStatus.is_repo
                                ? qsTr("Repo: %1  •  Branch: %2  •  ↑%3 ↓%4")
                                    .arg(repoStatus.github_slug || repoStatus.repo_root)
                                    .arg(repoStatus.branch || "main")
                                    .arg(repoStatus.ahead || 0)
                                    .arg(repoStatus.behind || 0)
                                : qsTr("Active folder is not a Git repository: %1").arg(appBridge.current_path)
                            font.pixelSize: 12
                            font.bold: true
                            elide: Text.ElideMiddle
                            Layout.fillWidth: true
                        }

                        Button {
                            text: qsTr("Refresh")
                            onClicked: dlg.refreshCurrentRepo()
                        }
                        Button {
                            visible: repoStatus.is_repo && repoStatus.github_slug && repoStatus.github_slug.length > 0
                            text: qsTr("Open on GitHub")
                            onClicked: appBridge.open_external_url("https://github.com/" + repoStatus.github_slug)
                        }
                        Button {
                            visible: !repoStatus.is_repo
                            text: qsTr("git init")
                            highlighted: true
                            onClicked: {
                                dlg.appendLog(appBridge.github_init_repo(appBridge.current_path))
                                dlg.refreshCurrentRepo()
                            }
                        }
                    }
                }

                // Publish current folder as new GitHub repo (shown when no GitHub remote yet)
                Rectangle {
                    visible: !repoStatus.is_repo || !(repoStatus.github_slug && repoStatus.github_slug.length > 0)
                    Layout.fillWidth: true
                    Layout.preferredHeight: 92
                    radius: 6
                    color: theme ? theme.sidebarColor : "#191e27"
                    border.color: theme ? theme.borderColor : "#353945"

                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: 10
                        spacing: 6
                        Label { text: qsTr("Publish Active Folder to a New GitHub Repository"); font.bold: true; font.pixelSize: 12 }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 6
                            TextField {
                                id: newRepoName
                                Layout.preferredWidth: 200
                                placeholderText: qsTr("repo-name")
                            }
                            TextField {
                                id: newRepoDesc
                                Layout.fillWidth: true
                                placeholderText: qsTr("Description (optional)")
                            }
                            CheckBox {
                                id: newRepoPrivate
                                text: qsTr("Private")
                            }
                            Button {
                                text: qsTr("Create & Push")
                                highlighted: true
                                onClicked: {
                                    var res = appBridge.github_create_repo(
                                        appBridge.current_path,
                                        newRepoName.text,
                                        newRepoDesc.text,
                                        newRepoPrivate.checked,
                                        true
                                    )
                                    dlg.appendLog(res)
                                    dlg.refreshCurrentRepo()
                                    dlg.refreshReposList()
                                }
                            }
                        }
                    }
                }

                // Branch, Sync & Commit controls when repo exists
                RowLayout {
                    visible: repoStatus.is_repo
                    Layout.fillWidth: true
                    spacing: 6

                    ComboBox {
                        id: branchCombo
                        Layout.preferredWidth: 170
                        model: repoStatus.branches || []
                        onActivated: function(idx) {
                            var target = textAt(idx)
                            if (target && target !== repoStatus.branch) {
                                dlg.appendLog(appBridge.github_checkout_branch(repoStatus.repo_root, target, false))
                                dlg.refreshCurrentRepo()
                            }
                        }
                    }
                    TextField {
                        id: newBranchInput
                        Layout.preferredWidth: 140
                        placeholderText: qsTr("New branch...")
                    }
                    Button {
                        text: qsTr("Create Branch")
                        enabled: newBranchInput.text.trim().length > 0
                        onClicked: {
                            dlg.appendLog(appBridge.github_checkout_branch(repoStatus.repo_root, newBranchInput.text, true))
                            newBranchInput.text = ""
                            dlg.refreshCurrentRepo()
                        }
                    }
                    Item { Layout.fillWidth: true }
                    Button {
                        text: qsTr("Pull")
                        onClicked: {
                            dlg.appendLog(appBridge.github_pull(repoStatus.repo_root))
                            dlg.refreshCurrentRepo()
                        }
                    }
                    Button {
                        text: qsTr("Push")
                        highlighted: true
                        onClicked: {
                            dlg.appendLog(appBridge.github_push(repoStatus.repo_root, false))
                            dlg.refreshCurrentRepo()
                        }
                    }
                    Button {
                        text: qsTr("Push + Tags")
                        onClicked: {
                            dlg.appendLog(appBridge.github_push(repoStatus.repo_root, true))
                            dlg.refreshCurrentRepo()
                        }
                    }
                }

                // Changes + Recent Commits split
                RowLayout {
                    visible: repoStatus.is_repo
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 8

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 6
                        color: theme ? theme.sidebarColor : "#191e27"
                        border.color: theme ? theme.borderColor : "#353945"

                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 8
                            spacing: 4
                            Label {
                                text: qsTr("Working Tree Changes (%1)").arg(repoStatus.changed_files ? repoStatus.changed_files.length : 0)
                                font.bold: true
                                font.pixelSize: 11
                            }
                            ListView {
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                clip: true
                                model: repoStatus.changed_files || []
                                ScrollBar.vertical: ScrollBar { width: 6 }
                                delegate: RowLayout {
                                    width: ListView.view.width
                                    spacing: 6
                                    Label {
                                        text: modelData.status
                                        font.family: "monospace"
                                        font.bold: true
                                        font.pixelSize: 11
                                        color: modelData.status === "??" ? "#34d399" : "#fbbf24"
                                        Layout.preferredWidth: 26
                                    }
                                    Label {
                                        text: modelData.path
                                        font.pixelSize: 11
                                        elide: Text.ElideMiddle
                                        Layout.fillWidth: true
                                    }
                                }
                            }
                        }
                    }

                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 6
                        color: theme ? theme.sidebarColor : "#191e27"
                        border.color: theme ? theme.borderColor : "#353945"

                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 8
                            spacing: 4
                            Label { text: qsTr("Recent Commits"); font.bold: true; font.pixelSize: 11 }
                            ListView {
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                clip: true
                                model: repoStatus.recent_commits || []
                                ScrollBar.vertical: ScrollBar { width: 6 }
                                delegate: Label {
                                    width: ListView.view.width
                                    text: modelData
                                    font.family: "monospace"
                                    font.pixelSize: 11
                                    elide: Text.ElideRight
                                    padding: 2
                                }
                            }
                        }
                    }
                }

                RowLayout {
                    visible: repoStatus.is_repo
                    Layout.fillWidth: true
                    spacing: 6
                    TextField {
                        id: commitMsgInput
                        Layout.fillWidth: true
                        placeholderText: qsTr("Commit message (stages all modified & untracked files)...")
                    }
                    Button {
                        text: qsTr("Stage All & Commit")
                        highlighted: true
                        enabled: commitMsgInput.text.trim().length > 0
                        onClicked: {
                            dlg.appendLog(appBridge.github_commit(repoStatus.repo_root, commitMsgInput.text))
                            commitMsgInput.text = ""
                            dlg.refreshCurrentRepo()
                        }
                    }
                    Button {
                        visible: dlg.selectedPathsText.length > 0
                        text: qsTr("Share Selected as Gist")
                        onClicked: {
                            dlg.appendLog(appBridge.github_create_gist(dlg.selectedPathsText, "Shared from KaaL File Explorer", false))
                            mainTabs.currentIndex = 3
                        }
                    }
                }

                Item {
                    visible: !repoStatus.is_repo
                    Layout.fillHeight: true
                }
            }

            // TAB 1: Repositories & Quick Clone
            ColumnLayout {
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    TextField {
                        id: cloneInput
                        Layout.fillWidth: true
                        placeholderText: qsTr("Clone URL or owner/repo (clones into %1)...").arg(appBridge.current_path)
                    }
                    Button {
                        text: qsTr("Clone Here")
                        highlighted: true
                        enabled: cloneInput.text.trim().length > 0
                        onClicked: {
                            var out = appBridge.github_clone_repo(cloneInput.text, appBridge.current_path)
                            dlg.appendLog(out)
                            cloneInput.text = ""
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    TextField {
                        id: repoSearchInput
                        Layout.fillWidth: true
                        placeholderText: qsTr("Filter your repositories or search GitHub...")
                        onAccepted: dlg.refreshReposList()
                    }
                    Button {
                        text: qsTr("Load / Search Repos")
                        onClicked: dlg.refreshReposList()
                    }
                }

                ListView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 6
                    model: dlg.reposList
                    ScrollBar.vertical: ScrollBar { width: 8 }

                    delegate: Rectangle {
                        width: ListView.view.width - 10
                        height: 68
                        radius: 6
                        color: theme ? theme.sidebarColor : "#191e27"
                        border.color: theme ? theme.borderColor : "#353945"

                        RowLayout {
                            anchors.fill: parent
                            anchors.margins: 10
                            spacing: 10

                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 2
                                RowLayout {
                                    spacing: 6
                                    Label {
                                        text: modelData.full_name
                                        font.bold: true
                                        font.pixelSize: 13
                                        color: theme ? theme.primaryColor : "#38bdf8"
                                    }
                                    Rectangle {
                                        color: modelData.private_repo ? "#7c2d12" : "#1e3a8a"
                                        radius: 4
                                        implicitWidth: visLbl.implicitWidth + 8
                                        implicitHeight: 16
                                        Label {
                                            id: visLbl
                                            anchors.centerIn: parent
                                            text: modelData.private_repo ? "PRIVATE" : "PUBLIC"
                                            font.pixelSize: 9
                                            color: "#ffffff"
                                        }
                                    }
                                    Label {
                                        text: "★ " + modelData.stargazers_count + "  •  " + modelData.default_branch
                                        font.pixelSize: 11
                                        color: theme ? theme.textSecondaryColor : "#94a3b8"
                                    }
                                }
                                Label {
                                    text: modelData.description || qsTr("No description")
                                    font.pixelSize: 11
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                    color: theme ? theme.textSecondaryColor : "#cbd5e1"
                                }
                            }

                            Button {
                                text: qsTr("Clone Here")
                                highlighted: true
                                onClicked: {
                                    dlg.appendLog(appBridge.github_clone_repo(modelData.clone_url || modelData.full_name, appBridge.current_path))
                                }
                            }
                            Button {
                                text: qsTr("Releases / CI")
                                onClicked: {
                                    dlg.refreshRepoDetails(modelData.full_name)
                                    mainTabs.currentIndex = 2
                                }
                            }
                            Button {
                                text: qsTr("Open")
                                onClicked: appBridge.open_external_url(modelData.html_url)
                            }
                        }
                    }
                }
            }

            // TAB 2: Releases, Actions CI & Issues
            ColumnLayout {
                spacing: 8

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 6
                    TextField {
                        id: slugInput
                        Layout.fillWidth: true
                        placeholderText: qsTr("owner/repo (e.g. Kaal581993/KAAL-FILE-EXPLORER)")
                    }
                    Button {
                        text: qsTr("Load Releases, CI & Issues")
                        highlighted: true
                        onClicked: dlg.refreshRepoDetails(slugInput.text)
                    }
                    Button {
                        visible: slugInput.text.trim().length > 0
                        text: qsTr("Open Actions")
                        onClicked: appBridge.open_external_url("https://github.com/" + slugInput.text.trim() + "/actions")
                    }
                }

                // Publish Release Form
                Rectangle {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 82
                    radius: 6
                    color: theme ? theme.sidebarColor : "#191e27"
                    border.color: theme ? theme.borderColor : "#353945"

                    ColumnLayout {
                        anchors.fill: parent
                        anchors.margins: 8
                        spacing: 4
                        Label { text: qsTr("Publish GitHub Release (creates & pushes Git tag if inside repo)"); font.bold: true; font.pixelSize: 11 }
                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 6
                            TextField { id: relTag; Layout.preferredWidth: 110; placeholderText: "v2.1.0" }
                            TextField { id: relTitle; Layout.preferredWidth: 160; placeholderText: qsTr("Release title") }
                            TextField { id: relNotes; Layout.fillWidth: true; placeholderText: qsTr("Release notes (leave blank for auto-notes)") }
                            CheckBox { id: relPre; text: qsTr("Pre-release") }
                            Button {
                                text: qsTr("Publish Release")
                                highlighted: true
                                onClicked: {
                                    dlg.appendLog(appBridge.github_publish_release(
                                        appBridge.current_path,
                                        slugInput.text,
                                        relTag.text,
                                        relTitle.text,
                                        relNotes.text,
                                        relPre.checked
                                    ))
                                    dlg.refreshRepoDetails(slugInput.text)
                                }
                            }
                        }
                    }
                }

                RowLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    spacing: 8

                    // Releases + CI Runs
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 6
                        color: theme ? theme.sidebarColor : "#191e27"
                        border.color: theme ? theme.borderColor : "#353945"

                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 8
                            spacing: 6
                            Label { text: qsTr("Recent Releases"); font.bold: true; font.pixelSize: 11 }
                            ListView {
                                Layout.fillWidth: true
                                Layout.preferredHeight: 110
                                clip: true
                                model: repoDetails.releases || []
                                delegate: RowLayout {
                                    width: ListView.view.width
                                    spacing: 6
                                    Label { text: modelData.tag_name; font.bold: true; font.pixelSize: 11; color: "#38bdf8" }
                                    Label { text: modelData.name; font.pixelSize: 11; elide: Text.ElideRight; Layout.fillWidth: true }
                                    Button {
                                        text: qsTr("View")
                                        implicitHeight: 22
                                        onClicked: appBridge.open_external_url(modelData.html_url)
                                    }
                                }
                            }

                            Label { text: qsTr("GitHub Actions Workflow Runs"); font.bold: true; font.pixelSize: 11 }
                            ListView {
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                clip: true
                                model: repoDetails.workflow_runs || []
                                delegate: RowLayout {
                                    width: ListView.view.width
                                    spacing: 6
                                    Label {
                                        text: modelData.conclusion === "success" ? "✓" : (modelData.status === "in_progress" ? "●" : "✗")
                                        font.bold: true
                                        color: modelData.conclusion === "success" ? "#22c55e" : (modelData.status === "in_progress" ? "#fbbf24" : "#ef4444")
                                    }
                                    Label { text: modelData.name + " (" + modelData.head_branch + ")"; font.pixelSize: 11; elide: Text.ElideRight; Layout.fillWidth: true }
                                    Button {
                                        text: qsTr("Open")
                                        implicitHeight: 22
                                        onClicked: appBridge.open_external_url(modelData.html_url)
                                    }
                                }
                            }
                        }
                    }

                    // Open Issues & PRs + Create Issue
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        radius: 6
                        color: theme ? theme.sidebarColor : "#191e27"
                        border.color: theme ? theme.borderColor : "#353945"

                        ColumnLayout {
                            anchors.fill: parent
                            anchors.margins: 8
                            spacing: 6
                            Label { text: qsTr("Open Issues & Pull Requests"); font.bold: true; font.pixelSize: 11 }
                            ListView {
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                clip: true
                                model: repoDetails.issues || []
                                delegate: RowLayout {
                                    width: ListView.view.width
                                    spacing: 6
                                    Label {
                                        text: (modelData.is_pr ? "PR #" : "#") + modelData.number
                                        font.bold: true
                                        font.pixelSize: 11
                                        color: modelData.is_pr ? "#a855f7" : "#34d399"
                                    }
                                    Label { text: modelData.title; font.pixelSize: 11; elide: Text.ElideRight; Layout.fillWidth: true }
                                    Button {
                                        text: qsTr("Open")
                                        implicitHeight: 22
                                        onClicked: appBridge.open_external_url(modelData.html_url)
                                    }
                                }
                            }

                            RowLayout {
                                Layout.fillWidth: true
                                spacing: 4
                                TextField {
                                    id: newIssueTitle
                                    Layout.fillWidth: true
                                    placeholderText: qsTr("New issue title...")
                                }
                                Button {
                                    text: qsTr("Create Issue")
                                    enabled: newIssueTitle.text.trim().length > 0 && slugInput.text.trim().length > 0
                                    onClicked: {
                                        dlg.appendLog(appBridge.github_create_issue(slugInput.text, newIssueTitle.text, ""))
                                        newIssueTitle.text = ""
                                        dlg.refreshRepoDetails(slugInput.text)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // TAB 3: Full Output Log
            ScrollView {
                TextArea {
                    readOnly: true
                    selectByMouse: true
                    text: dlg.logOutput
                    font.family: "monospace"
                    font.pixelSize: 11
                    wrapMode: TextEdit.Wrap
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Label {
                text: repoStatus.is_repo && repoStatus.github_slug
                    ? qsTr("Linked GitHub Repo: %1").arg(repoStatus.github_slug)
                    : qsTr("Tip: Navigate into any cloned folder and press Pull / Commit / Push or Clone a repo right into the active folder.")
                font.pixelSize: 11
                color: theme ? theme.textSecondaryColor : "#94a3b8"
                Layout.fillWidth: true
                elide: Text.ElideRight
            }
            Button {
                text: qsTr("Close")
                onClicked: dlg.close()
            }
        }
    }
}

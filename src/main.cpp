// Main C++ entry point for Qt application
// This bridges to the Rust core library

#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QIcon>
#include <QDir>
#include <QStandardPaths>
#include <QLoggingCategory>
#include <QCommandLineParser>
#include <QCommandLineOption>
#include <QUrl>
#include <QAbstractListModel>
#include <QModelIndex>
#include <QAbstractItemModel>
#include <QDateTime>
#include <QVariant>
#include <QHash>
#include <QByteArray>

// Rust FFI declarations
extern "C" {
    // Core functions
    void* kaal_app_state_new(const char* config_path);
    void kaal_app_state_free(void* state);
    const char* kaal_app_state_home_path(void* state);
    const char* kaal_app_state_desktop_path(void* state);
    const char* kaal_app_state_documents_path(void* state);
    const char* kaal_app_state_downloads_path(void* state);
    const char* kaal_app_state_music_path(void* state);
    const char* kaal_app_state_pictures_path(void* state);
    const char* kaal_app_state_videos_path(void* state);
    
    // File system
    void* kaal_fs_model_new(void* app_state);
    void kaal_fs_model_free(void* model);
    void kaal_fs_model_set_root_path(void* model, const char* path);
    void kaal_fs_model_set_show_hidden(void* model, bool show);
    void kaal_fs_model_refresh(void* model);
    int kaal_fs_model_row_count(void* model);
    void* kaal_fs_model_get_item(void* model, int index);
    
    // File item
    const char* kaal_file_item_name(void* item);
    const char* kaal_file_item_path(void* item);
    bool kaal_file_item_is_dir(void* item);
    bool kaal_file_item_is_symlink(void* item);
    long long kaal_file_item_size(void* item);
    long long kaal_file_item_modified(void* item);
    const char* kaal_file_item_mime_type(void* item);
    const char* kaal_file_item_icon(void* item);
    
    // Sharing
    void* kaal_sharing_manager_new(void* app_state);
    void kaal_sharing_manager_free(void* manager);
    void kaal_sharing_manager_start(void* manager);
    void kaal_sharing_manager_stop(void* manager);
    bool kaal_sharing_manager_is_enabled(void* manager);
    void kaal_sharing_manager_set_enabled(void* manager, bool enabled);
    int kaal_sharing_manager_connected_peers(void* manager);
    const char* kaal_sharing_manager_send_files(void* manager, const char* peer_id, const char** files, int count);
    
    // Network discovery
    void* kaal_network_discovery_new(void* app_state);
    void kaal_network_discovery_free(void* discovery);
    void kaal_network_discovery_start(void* discovery);
    void kaal_network_discovery_stop(void* discovery);
    void kaal_network_discovery_refresh(void* discovery);
    int kaal_network_discovery_peer_count(void* discovery);
    void* kaal_network_discovery_get_peer(void* discovery, int index);
    
    // Peer device
    const char* kaal_peer_id(void* peer);
    const char* kaal_peer_name(void* peer);
    const char* kaal_peer_ip(void* peer);
    int kaal_peer_port(void* peer);
    const char* kaal_peer_device_type(void* peer);
    int kaal_peer_capabilities(void* peer, const char** caps, int max_caps);
}

// Helper to convert Rust string to QString
QString fromRust(const char* rust_str) {
    if (!rust_str) return QString();
    return QString::fromUtf8(rust_str);
}

class FileItem : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString name READ name CONSTANT)
    Q_PROPERTY(QString path READ path CONSTANT)
    Q_PROPERTY(bool isDir READ isDir CONSTANT)
    Q_PROPERTY(bool isSymlink READ isSymlink CONSTANT)
    Q_PROPERTY(qint64 size READ size CONSTANT)
    Q_PROPERTY(qint64 modified READ modified CONSTANT)
    Q_PROPERTY(QString mimeType READ mimeType CONSTANT)
    Q_PROPERTY(QString icon READ icon CONSTANT)
    Q_PROPERTY(QString sizeText READ sizeText CONSTANT)
    Q_PROPERTY(QString modifiedText READ modifiedText CONSTANT)

public:
    explicit FileItem(void* rust_item, QObject* parent = nullptr)
        : QObject(parent), m_item(rust_item) {}

    QString name() const { return fromRust(kaal_file_item_name(m_item)); }
    QString path() const { return fromRust(kaal_file_item_path(m_item)); }
    bool isDir() const { return kaal_file_item_is_dir(m_item); }
    bool isSymlink() const { return kaal_file_item_is_symlink(m_item); }
    qint64 size() const { return kaal_file_item_size(m_item); }
    qint64 modified() const { return kaal_file_item_modified(m_item); }
    QString mimeType() const { return fromRust(kaal_file_item_mime_type(m_item)); }
    QString icon() const { return fromRust(kaal_file_item_icon(m_item)); }

    QString sizeText() const {
        qint64 s = size();
        if (s < 1024) return QString("%1 B").arg(s);
        if (s < 1024*1024) return QString("%1 KB").arg(s/1024.0, 0, 'f', 1);
        if (s < 1024*1024*1024) return QString("%1 MB").arg(s/(1024.0*1024), 0, 'f', 1);
        return QString("%1 GB").arg(s/(1024.0*1024*1024), 0, 'f', 1);
    }

    QString modifiedText() const {
        return QDateTime::fromSecsSinceEpoch(modified()).toString("yyyy-MM-dd hh:mm");
    }

private:
    void* m_item;
};

class FileSystemModel : public QAbstractListModel {
    Q_OBJECT
    Q_PROPERTY(QString rootPath READ rootPath WRITE setRootPath NOTIFY rootPathChanged)
    Q_PROPERTY(bool showHidden READ showHidden WRITE setShowHidden NOTIFY showHiddenChanged)

public:
    enum Roles {
        NameRole = Qt::UserRole + 1,
        PathRole,
        IsDirRole,
        IsSymlinkRole,
        SizeRole,
        ModifiedRole,
        MimeTypeRole,
        IconRole,
        SizeTextRole,
        ModifiedTextRole
    };

    explicit FileSystemModel(void* rust_model, QObject* parent = nullptr)
        : QAbstractListModel(parent), m_model(rust_model) {
        m_roleNames[NameRole] = "name";
        m_roleNames[PathRole] = "path";
        m_roleNames[IsDirRole] = "isDir";
        m_roleNames[IsSymlinkRole] = "isSymlink";
        m_roleNames[SizeRole] = "size";
        m_roleNames[ModifiedRole] = "modified";
        m_roleNames[MimeTypeRole] = "mimeType";
        m_roleNames[IconRole] = "icon";
        m_roleNames[SizeTextRole] = "sizeText";
        m_roleNames[ModifiedTextRole] = "modifiedText";
    }

    ~FileSystemModel() { kaal_fs_model_free(m_model); }

    int rowCount(const QModelIndex& = QModelIndex()) const override {
        return kaal_fs_model_row_count(m_model);
    }

    QVariant data(const QModelIndex& index, int role) const override {
        if (!index.isValid() || index.row() >= rowCount()) return QVariant();
        
        void* item = kaal_fs_model_get_item(m_model, index.row());
        if (!item) return QVariant();

        switch (role) {
            case NameRole: return fromRust(kaal_file_item_name(item));
            case PathRole: return fromRust(kaal_file_item_path(item));
            case IsDirRole: return kaal_file_item_is_dir(item);
            case IsSymlinkRole: return kaal_file_item_is_symlink(item);
            case SizeRole: return kaal_file_item_size(item);
            case ModifiedRole: return kaal_file_item_modified(item);
            case MimeTypeRole: return fromRust(kaal_file_item_mime_type(item));
            case IconRole: return fromRust(kaal_file_item_icon(item));
            case SizeTextRole: {
                qint64 s = kaal_file_item_size(item);
                if (s < 1024) return QString("%1 B").arg(s);
                if (s < 1024*1024) return QString("%1 KB").arg(s/1024.0, 0, 'f', 1);
                if (s < 1024*1024*1024) return QString("%1 MB").arg(s/(1024.0*1024), 0, 'f', 1);
                return QString("%1 GB").arg(s/(1024.0*1024*1024), 0, 'f', 1);
            }
            case ModifiedTextRole: {
                return QDateTime::fromSecsSinceEpoch(kaal_file_item_modified(item)).toString("yyyy-MM-dd hh:mm");
            }
            default: return QVariant();
        }
    }

    QHash<int, QByteArray> roleNames() const override { return m_roleNames; }

    QString rootPath() const { return m_rootPath; }
    void setRootPath(const QString& path) {
        if (m_rootPath != path) {
            m_rootPath = path;
            kaal_fs_model_set_root_path(m_model, path.toUtf8().constData());
            emit rootPathChanged();
        }
    }

    bool showHidden() const { return m_showHidden; }
    void setShowHidden(bool show) {
        if (m_showHidden != show) {
            m_showHidden = show;
            kaal_fs_model_set_show_hidden(m_model, show);
            emit showHiddenChanged();
        }
    }

    Q_INVOKABLE void refresh() { kaal_fs_model_refresh(m_model); }

signals:
    void rootPathChanged();
    void showHiddenChanged();

private:
    void* m_model;
    QString m_rootPath;
    bool m_showHidden = false;
    QHash<int, QByteArray> m_roleNames;
};

class PeerDevice : public QObject {
    Q_OBJECT
    Q_PROPERTY(QString id READ id CONSTANT)
    Q_PROPERTY(QString name READ name CONSTANT)
    Q_PROPERTY(QString ip READ ip CONSTANT)
    Q_PROPERTY(int port READ port CONSTANT)
    Q_PROPERTY(QString deviceType READ deviceType CONSTANT)
    Q_PROPERTY(QStringList capabilities READ capabilities CONSTANT)

public:
    explicit PeerDevice(void* rust_peer, QObject* parent = nullptr)
        : QObject(parent), m_peer(rust_peer) {}

    QString id() const { return fromRust(kaal_peer_id(m_peer)); }
    QString name() const { return fromRust(kaal_peer_name(m_peer)); }
    QString ip() const { return fromRust(kaal_peer_ip(m_peer)); }
    int port() const { return kaal_peer_port(m_peer); }
    QString deviceType() const { return fromRust(kaal_peer_device_type(m_peer)); }
    QStringList capabilities() const {
        QStringList caps;
        const char* cap_array[16];
        int count = kaal_peer_capabilities(m_peer, cap_array, 16);
        for (int i = 0; i < count; ++i) {
            caps << fromRust(cap_array[i]);
        }
        return caps;
    }

private:
    void* m_peer;
};

class NetworkDiscovery : public QObject {
    Q_OBJECT
    Q_PROPERTY(int peerCount READ peerCount NOTIFY peersChanged)

public:
    explicit NetworkDiscovery(void* rust_discovery, QObject* parent = nullptr)
        : QObject(parent), m_discovery(rust_discovery) {
        // Connect to Rust signals (TBW)
    }

    ~NetworkDiscovery() { kaal_network_discovery_free(m_discovery); }

    int peerCount() const { return kaal_network_discovery_peer_count(m_discovery); }
    PeerDevice* peerAt(int index) {
        void* peer = kaal_network_discovery_get_peer(m_discovery, index);
        return peer ? new PeerDevice(peer, this) : nullptr;
    }

    Q_INVOKABLE void start() { kaal_network_discovery_start(m_discovery); }
    Q_INVOKABLE void stop() { kaal_network_discovery_stop(m_discovery); }
    Q_INVOKABLE void refresh() { kaal_network_discovery_refresh(m_discovery); }

signals:
    void peersChanged();
    void peerFound(PeerDevice* peer);
    void peerLost(const QString& id);

private:
    void* m_discovery;
};

class SharingManager : public QObject {
    Q_OBJECT
    Q_PROPERTY(bool enabled READ enabled WRITE setEnabled NOTIFY enabledChanged)
    Q_PROPERTY(int connectedPeers READ connectedPeers NOTIFY connectedPeersChanged)

public:
    explicit SharingManager(void* rust_manager, QObject* parent = nullptr)
        : QObject(parent), m_manager(rust_manager) {}

    ~SharingManager() { kaal_sharing_manager_free(m_manager); }

    bool enabled() const { return kaal_sharing_manager_is_enabled(m_manager); }
    void setEnabled(bool enable) {
        if (enabled() != enable) {
            kaal_sharing_manager_set_enabled(m_manager, enable);
            emit enabledChanged();
        }
    }

    int connectedPeers() const { return kaal_sharing_manager_connected_peers(m_manager); }

    Q_INVOKABLE void start() { kaal_sharing_manager_start(m_manager); }
    Q_INVOKABLE void stop() { kaal_sharing_manager_stop(m_manager); }
    Q_INVOKABLE QString sendFiles(const QString& peerId, const QStringList& files) {
        QByteArray peerIdBytes = peerId.toUtf8();
        QVector<const char*> filePtrs;
        for (const QString& f : files) {
            filePtrs.append(f.toUtf8().constData());
        }
        const char* result = kaal_sharing_manager_send_files(m_manager, peerIdBytes.constData(), filePtrs.data(), filePtrs.size());
        return fromRust(result);
    }

signals:
    void enabledChanged();
    void connectedPeersChanged();
    void transferStarted(const QString& id);
    void transferProgress(const QString& id, qint64 transferred, qint64 total);
    void transferCompleted(const QString& id);
    void transferFailed(const QString& id, const QString& error);
    void incomingRequest(const QString& id, const QString& peerName, const QStringList& files, qint64 totalSize);

private:
    void* m_manager;
};

class AppState : public QObject {
    Q_OBJECT
    Q_PROPERTY(FileSystemModel* fileSystemModel READ fileSystemModel CONSTANT)
    Q_PROPERTY(SharingManager* sharingManager READ sharingManager CONSTANT)
    Q_PROPERTY(NetworkDiscovery* networkDiscovery READ networkDiscovery CONSTANT)
    Q_PROPERTY(QString homePath READ homePath CONSTANT)
    Q_PROPERTY(QString desktopPath READ desktopPath CONSTANT)
    Q_PROPERTY(QString documentsPath READ documentsPath CONSTANT)
    Q_PROPERTY(QString downloadsPath READ downloadsPath CONSTANT)
    Q_PROPERTY(QString musicPath READ musicPath CONSTANT)
    Q_PROPERTY(QString picturesPath READ picturesPath CONSTANT)
    Q_PROPERTY(QString videosPath READ videosPath CONSTANT)

public:
    explicit AppState(const QString& configPath = QString(), QObject* parent = nullptr)
        : QObject(parent) {
        QByteArray configBytes = configPath.toUtf8();
        m_state = kaal_app_state_new(configBytes.constData());
        
        m_fsModel = new FileSystemModel(kaal_fs_model_new(m_state), this);
        m_sharingManager = new SharingManager(kaal_sharing_manager_new(m_state), this);
        m_networkDiscovery = new NetworkDiscovery(kaal_network_discovery_new(m_state), this);
    }

    ~AppState() { kaal_app_state_free(m_state); }

    FileSystemModel* fileSystemModel() const { return m_fsModel; }
    SharingManager* sharingManager() const { return m_sharingManager; }
    NetworkDiscovery* networkDiscovery() const { return m_networkDiscovery; }

    QString homePath() const { return fromRust(kaal_app_state_home_path(m_state)); }
    QString desktopPath() const { return fromRust(kaal_app_state_desktop_path(m_state)); }
    QString documentsPath() const { return fromRust(kaal_app_state_documents_path(m_state)); }
    QString downloadsPath() const { return fromRust(kaal_app_state_downloads_path(m_state)); }
    QString musicPath() const { return fromRust(kaal_app_state_music_path(m_state)); }
    QString picturesPath() const { return fromRust(kaal_app_state_pictures_path(m_state)); }
    QString videosPath() const { return fromRust(kaal_app_state_videos_path(m_state)); }

private:
    void* m_state;
    FileSystemModel* m_fsModel;
    SharingManager* m_sharingManager;
    NetworkDiscovery* m_networkDiscovery;
};

int main(int argc, char* argv[]) {
    QGuiApplication app(argc, argv);
    app.setApplicationName("KaaL File Explorer");
    app.setApplicationVersion("0.1.0");
    app.setOrganizationName("KaaL");
    app.setOrganizationDomain("kaal.org");
    app.setWindowIcon(QIcon(":/icons/app-icon.svg"));

    QCommandLineParser parser;
    parser.setApplicationDescription("Universal Linux File Explorer with LAN Airdrop");
    parser.addHelpOption();
    parser.addVersionOption();
    
    QCommandLineOption pathOption(QStringList{"p", "path"}, "Start in specific directory", "path");
    parser.addOption(pathOption);
    
    QCommandLineOption debugOption(QStringList{"d", "debug"}, "Enable debug logging");
    parser.addOption(debugOption);
    
    QCommandLineOption noSharingOption(QStringList{"no-sharing"}, "Disable LAN sharing");
    parser.addOption(noSharingOption);
    
    QCommandLineOption configOption(QStringList{"c", "config"}, "Custom config file", "file");
    parser.addOption(configOption);
    
    parser.process(app);

    if (parser.isSet(debugOption)) {
        QLoggingCategory::setFilterRules("*.debug=true");
    }

    // Create app state
    QString configPath = parser.value(configOption);
    AppState appState(configPath);

    // Setup QML engine
    QQmlApplicationEngine engine;
    engine.rootContext()->setContextProperty("appState", &appState);

    // Register types
    qmlRegisterType<FileItem>("KaaL", 1, 0, "FileItem");
    qmlRegisterType<PeerDevice>("KaaL", 1, 0, "PeerDevice");

    // Load QML
    const QUrl url(QStringLiteral("qrc:/main.qml"));
    QObject::connect(&engine, &QQmlApplicationEngine::objectCreated,
                     &app, [url](QObject* obj, const QUrl& objUrl) {
        if (!obj && url == objUrl)
            QCoreApplication::exit(-1);
    }, Qt::QueuedConnection);

    engine.load(url);

    if (engine.rootObjects().isEmpty()) {
        return -1;
    }

    // Start sharing if enabled
    if (!parser.isSet(noSharingOption)) {
        appState.sharingManager()->start();
        appState.networkDiscovery()->start();
    }

    // Set initial path if provided
    if (parser.isSet(pathOption)) {
        appState.fileSystemModel()->setRootPath(parser.value(pathOption));
    }

    return app.exec();
}

#include "main.moc"
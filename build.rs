use cxx_qt_build::CxxQtBuilder;
use std::path::PathBuf;

/// Generate the Qt C++ UI code at build time.
///
/// The main window and its signal wiring live here as generated build
/// artifacts — identical to how cxx-qt itself generates C++ glue code.
/// The project source tree contains only .rs and .toml files.
fn main() {
    // Be explicit about what should trigger a rebuild. Without this, cargo
    // walks the entire package directory to fingerprint it, which breaks
    // under makepkg because its `pkg/` staging dir (created by fakeroot)
    // lives inside the tree and isn't readable by the build user.
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=Cargo.lock");

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    // Write generated C++ files
    let header_path = out_dir.join("main_window.h");
    let source_path = out_dir.join("main_window.cpp");
    std::fs::write(&header_path, MAIN_WINDOW_H).expect("Failed to write main_window.h");
    std::fs::write(&source_path, MAIN_WINDOW_CPP).expect("Failed to write main_window.cpp");

    // SAFETY: cc_builder callback only adds include paths
    unsafe {
        CxxQtBuilder::new()
            .file("src/ui/bridge.rs")
            .qt_module("Widgets")
            .cpp_file(header_path)
            .cpp_file(source_path)
            .cc_builder(|cc| {
                cc.include("/usr/include/qtermwidget6");
                cc.include(&out_dir);
            })
            .build();
    }

    // Link to qtermwidget6
    println!("cargo:rustc-link-lib=qtermwidget6");
}

// ---------------------------------------------------------------------------
// Generated C++ — main_window.h
// ---------------------------------------------------------------------------
const MAIN_WINDOW_H: &str = r#"
#ifndef KRUSTYSSH_MAIN_WINDOW_H
#define KRUSTYSSH_MAIN_WINDOW_H

#include <QMainWindow>
#include <QSplitter>
#include <QTabWidget>
#include <QListWidget>
#include <QLineEdit>
#include <QPushButton>
#include <QVBoxLayout>
#include <QHBoxLayout>
#include <QLabel>
#include <QTimer>
#include <QMessageBox>
#include <QInputDialog>
#include <QFileDialog>
#include <QApplication>
#include <QIcon>
#include <QFile>
#include <QFont>
#include <QStyle>
#include <QDialog>
#include <QDialogButtonBox>
#include <QCheckBox>
#include <QComboBox>
#include <QClipboard>
#include <QGridLayout>
#include <QGroupBox>
#include <QEvent>
#include <QResizeEvent>
#include <QPalette>
#include <QSettings>
#include <QStandardPaths>
#include <QColor>
#include <QMap>
#include <QTreeWidget>
#include <QTreeWidgetItem>
#include <QHeaderView>
#include <QDir>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonObject>
#include <QJsonDocument>
#include <QMenu>
#include <QFontComboBox>
#include <QStackedWidget>
#include <QFormLayout>
#include <QGroupBox>
#include <QSpinBox>
#include <QToolButton>
#include <QToolTip>
#include <QStatusBar>
#include <QPolygonF>
#include <QPainterPath>
#include <QPixmap>
#include <QPainter>
#include <QFontMetrics>
#include <QPlainTextEdit>
#include <QProgressBar>
#include <QShortcut>
#include <QKeySequence>
#include <QMimeDatabase>
#include <QMimeType>
#include <QMimeData>
#include <QUrl>
#include <QDateTime>
#include <QElapsedTimer>
#include <QSet>
#include <QHash>
#include <QFontDatabase>
#include <QRadioButton>
#include <QDragEnterEvent>
#include <QDragMoveEvent>
#include <QDropEvent>
#include <functional>
#include <memory>

class QTermWidget;

#include "src/ui/bridge.cxxqt.h"

// ─── SFTP Tab Widget ──────────────────────────────────────
// Dual-pane file manager in the style of classic FTP clients:
//   * local site on the left, remote site on the right
//   * a status / queue / failed / successful area underneath
//   * a progress strip at the bottom with a cancel button
// All remote ops go through AppController::send_sftp_command (JSON).
// Events arrive from MainWindow::onPollEvents via handleSftpEvent().
class SftpTab : public QWidget {
public:
    SftpTab(AppController *controller, const QString &sessionId, QWidget *parent = nullptr);

    // Called from MainWindow::onPollEvents when an sftp_* event arrives
    // for this session. `type` is the event type minus the "sftp_" prefix.
    void handleSftpEvent(const QString &type, const QJsonObject &event);

    bool hasActiveTransfers() const { return m_activeBatches > 0; }

protected:
    bool eventFilter(QObject *obj, QEvent *event) override;

private:
    struct Entry {
        QString name;
        bool isDir;
    };

    // UI construction
    QWidget *buildPane(bool isLocal);
    QWidget *buildBottomArea();
    QTreeWidget *makeTransferList(bool withReason);

    // Listing
    void rebuildLocalList();
    void populateRemoteList(const QString &path, const QJsonArray &entries);
    void updateSummary(bool isLocal);
    void updateActions();
    void updateTabTitles();
    QList<Entry> selectedEntries(QTreeWidget *tree) const;

    // Logging / status
    void appendLog(const QString &level, const QString &msg);
    void setStatus(const QString &msg);

    // Navigation
    void navLocalTo(const QString &path);
    void navLocalUp();
    void navRemoteTo(const QString &path);
    void navRemoteUp();
    void refreshRemote();
    void activateLocal(QTreeWidgetItem *item);
    void activateRemote(QTreeWidgetItem *item);

    // Transfers
    void uploadSelected(const QString &remoteDir);
    void downloadSelected(const QString &localDir);
    void uploadLocalPaths(const QStringList &paths, const QString &remoteDir);
    void downloadRemotePaths(const QStringList &paths, const QString &localDir);
    void retryFailed();
    void cancelTransfers();
    void showConflictDialog(const QJsonObject &event);
    void resetProgress();

    // File operations
    void doDeleteLocal();
    void doDeleteRemote();
    void doNewFolderLocal();
    void doNewFolderRemote();
    void doRenameLocal();
    void doRenameRemote();
    void showLocalMenu(const QPoint &pos);
    void showRemoteMenu(const QPoint &pos);

    // Helpers
    void sendCmd(const QJsonObject &obj);
    static QString remoteJoin(const QString &base, const QString &name);
    static QString remoteParent(const QString &path);
    static QString remoteBaseName(const QString &path);
    static QString formatSize(qint64 bytes);
    static bool removeLocalRecursive(const QString &path);

    AppController *m_controller;
    QString m_sessionId;
    bool m_connected;
    bool m_showHidden;

    QString m_localPath;
    QString m_remotePath;
    QString m_remoteHome;
    QJsonArray m_remoteEntries;

    // Panes
    QTreeWidget *m_localTree;
    QTreeWidget *m_remoteTree;
    QLineEdit *m_localPathEdit;
    QLineEdit *m_remotePathEdit;
    QLabel *m_localSummary;
    QLabel *m_remoteSummary;
    QWidget *m_remotePane;

    // Toolbar
    QToolButton *m_uploadBtn;
    QToolButton *m_downloadBtn;
    QToolButton *m_cancelBtn;
    QLabel *m_statusLabel;

    // Bottom area
    QTabWidget *m_bottomTabs;
    QPlainTextEdit *m_log;
    QTreeWidget *m_queueTree;
    QTreeWidget *m_failedTree;
    QTreeWidget *m_doneTree;
    QHash<QString, QTreeWidgetItem *> m_queueItems; // "batch:index" -> row
    QHash<qint64, QString> m_batchDirection;
    int m_activeBatches;
    QElapsedTimer m_clock;

    // Progress strip
    QLabel *m_currentLabel;
    QProgressBar *m_fileBar;
    QProgressBar *m_totalBar;
    QLabel *m_rateLabel;
    double m_rate;
    qint64 m_rateBatch;
    qint64 m_rateSampleMs;
    qint64 m_rateSampleBytes;
};

class MainWindow : public QMainWindow {
    Q_OBJECT

public:
    explicit MainWindow(QWidget *parent = nullptr);
    ~MainWindow() override;
    bool eventFilter(QObject *obj, QEvent *event) override;

private slots:
    void onAddConnection();
    void onConnectSsh(int index);
    void onConnectSftp(int index);
    void onEditConnection(int index);
    void onDeleteConnection(int index);
    void onKeyManager();
    void onPreferences();
    void onBackupConnections();
    void onRestoreConnections();
    void onSearchChanged(const QString &text);
    void onTabCloseRequested(int tabIndex);
    void onPollEvents();

private:
    void setupUi();
    void setupSidebar();
    void setupStyleSheet();
    void applyAppFont();
    void refreshConnectionList();
    void showPasswordDialog(int connIndex, bool isSftp);
    void showConnectionDialog(int editIndex);
    void addTerminalTab(const QString &sessionId, const QString &title);
    void addSftpTab(const QString &sessionId, const QString &title);

    AppController *m_controller;

    QSplitter *m_splitter;
    QTabWidget *m_tabWidget;
    QListWidget *m_connectionList;
    QLineEdit *m_searchBox;
    QTimer *m_pollTimer;

    QMap<int, QString> m_tabSessions;
    QMap<QString, int> m_sessionTabs;
    QMap<QString, int> m_sessionSlaveFds;
    QMap<QString, QByteArray> m_pendingOutput;
    QMap<QString, SftpTab *> m_sftpTabs;
};

#endif // KRUSTYSSH_MAIN_WINDOW_H
"#;

// ---------------------------------------------------------------------------
// Generated C++ — main_window.cpp
// ---------------------------------------------------------------------------
const MAIN_WINDOW_CPP: &str = r#"
#include "main_window.h"
#include <qtermwidget.h>
#include <QJsonDocument>
#include <QJsonArray>
#include <QJsonObject>
#include <unistd.h>
#include <termios.h>
#include <fcntl.h>
#include <cerrno>

// No app-wide stylesheet — the app inherits the system Qt theme
// (Breeze/Fusion/etc.) in full so buttons, inputs, tabs, scrollbars
// and checkboxes render natively and follow light/dark preference.
// (Any QSS rule on a widget class — even layout-only — makes Qt fall
// back to a non-native render for that class, so we avoid them.)
static const char *APP_STYLESHEET = "";

// ─────────────────────────── SftpTab ───────────────────────────

namespace {

enum FileRoles {
    NameRole = Qt::UserRole,
    IsDirRole,
    SizeRole,
    MtimeRole,
    IsParentRole,
};

enum FileColumns { ColName = 0, ColSize, ColType, ColModified, ColPerms, ColOwner };
enum TransferColumns { TColDirection = 0, TColLocal, TColRemote, TColSize, TColStatus };

// Tree row that keeps ".." on top and folders before files whatever the
// sort column/order, like a classic FTP client.
class FileItem : public QTreeWidgetItem {
public:
    using QTreeWidgetItem::QTreeWidgetItem;

    bool operator<(const QTreeWidgetItem &other) const override
    {
        QTreeWidget *tw = treeWidget();
        bool asc = !tw || tw->header()->sortIndicatorOrder() == Qt::AscendingOrder;
        int col = tw ? tw->sortColumn() : 0;

        bool aParent = data(0, IsParentRole).toBool();
        bool bParent = other.data(0, IsParentRole).toBool();
        if (aParent != bParent) return asc ? aParent : bParent;

        bool aDir = data(0, IsDirRole).toBool();
        bool bDir = other.data(0, IsDirRole).toBool();
        if (aDir != bDir) return asc ? aDir : bDir;

        if (col == ColSize) {
            qint64 a = data(0, SizeRole).toLongLong();
            qint64 b = other.data(0, SizeRole).toLongLong();
            if (a != b) return a < b;
        } else if (col == ColModified) {
            qint64 a = data(0, MtimeRole).toLongLong();
            qint64 b = other.data(0, MtimeRole).toLongLong();
            if (a != b) return a < b;
        } else if (col != ColName) {
            int c = QString::localeAwareCompare(text(col), other.text(col));
            if (c != 0) return c < 0;
        }
        return QString::localeAwareCompare(
                   data(0, NameRole).toString().toLower(),
                   other.data(0, NameRole).toString().toLower()) < 0;
    }
};

// Simple line-art icons for the connection list's action buttons, used only
// when the system icon theme has none of the preferred names. Drawn in the
// palette's button text colour so they still match light and dark themes.
enum class ActionGlyph { Terminal, File, Edit, Trash };

QIcon drawnActionIcon(ActionGlyph glyph)
{
    QIcon icon;
    QColor fg = qApp->palette().color(QPalette::ButtonText);
    for (int size : {16, 20, 24, 32, 40, 48}) {
        QPixmap pm(size, size);
        pm.fill(Qt::transparent);
        QPainter p(&pm);
        p.setRenderHint(QPainter::Antialiasing);
        p.scale(size / 24.0, size / 24.0);
        QPen pen(fg, 1.6, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin);
        p.setPen(pen);
        p.setBrush(Qt::NoBrush);
        switch (glyph) {
        case ActionGlyph::Terminal:
            p.drawRoundedRect(QRectF(2.5, 4.5, 19, 15), 2, 2);
            p.drawPolyline(QPolygonF({QPointF(6.5, 9), QPointF(9.5, 12), QPointF(6.5, 15)}));
            p.drawLine(QPointF(11.5, 15), QPointF(16.5, 15));
            break;
        case ActionGlyph::File:
            p.drawPolygon(QPolygonF({QPointF(5.5, 2.5), QPointF(14, 2.5), QPointF(18.5, 7),
                                     QPointF(18.5, 21.5), QPointF(5.5, 21.5)}));
            p.drawPolyline(QPolygonF({QPointF(14, 2.5), QPointF(14, 7), QPointF(18.5, 7)}));
            p.drawLine(QPointF(8.5, 12), QPointF(15.5, 12));
            p.drawLine(QPointF(8.5, 15.5), QPointF(15.5, 15.5));
            break;
        case ActionGlyph::Edit: {
            // Pencil
            p.drawPolygon(QPolygonF({QPointF(15.5, 3.5), QPointF(19.5, 7.5), QPointF(9, 18),
                                     QPointF(4, 19.5), QPointF(5.5, 14.5)}));
            p.drawLine(QPointF(13.5, 5.5), QPointF(17.5, 9.5));
            // Scribble
            QPainterPath sc;
            sc.moveTo(11, 21.5);
            sc.cubicTo(13, 19.5, 14, 23, 16, 21);
            sc.cubicTo(18, 19, 19, 22.5, 21.5, 20.5);
            p.drawPath(sc);
            break;
        }
        case ActionGlyph::Trash:
            p.drawLine(QPointF(3.5, 6.5), QPointF(20.5, 6.5));
            p.drawPolyline(QPolygonF({QPointF(9, 6.5), QPointF(9.5, 3.5), QPointF(14.5, 3.5), QPointF(15, 6.5)}));
            p.drawPolygon(QPolygonF({QPointF(5.5, 6.5), QPointF(18.5, 6.5), QPointF(17.3, 21.5), QPointF(6.7, 21.5)}));
            p.drawLine(QPointF(10, 10), QPointF(10.3, 18));
            p.drawLine(QPointF(14, 10), QPointF(13.7, 18));
            break;
        }
        p.end();
        icon.addPixmap(pm);
    }
    return icon;
}

QIcon themedIcon(const char *name, QStyle::StandardPixmap fallback)
{
    return QIcon::fromTheme(QString::fromLatin1(name), qApp->style()->standardIcon(fallback));
}

struct TypeInfo {
    QIcon icon;
    QString description;
};

// Icon + human readable type for a file name, cached by suffix.
TypeInfo typeInfoFor(const QString &fileName)
{
    static QHash<QString, TypeInfo> cache;
    static QMimeDatabase db;
    QString suffix = QFileInfo(fileName).suffix().toLower();
    auto it = cache.constFind(suffix);
    if (it != cache.constEnd()) return it.value();

    QMimeType mime = db.mimeTypeForFile(fileName, QMimeDatabase::MatchExtension);
    QIcon fallback = qApp->style()->standardIcon(QStyle::SP_FileIcon);
    TypeInfo info;
    info.icon = QIcon::fromTheme(mime.iconName(), QIcon::fromTheme(mime.genericIconName(), fallback));
    bool dotfile = fileName.startsWith(QLatin1Char('.')) && !fileName.mid(1).contains(QLatin1Char('.'));
    if (suffix.isEmpty() || dotfile)
        info.description = QStringLiteral("File");
    else if (mime.isDefault() || mime.comment().isEmpty())
        info.description = suffix.toUpper() + QStringLiteral(" file");
    else
        info.description = mime.comment();
    cache.insert(suffix, info);
    return info;
}

// File names may legally contain newlines; show them as a visible symbol
// instead of letting the row cut the name off.
QString displayName(const QString &name)
{
    QString d = name;
    d.replace(QLatin1Char('\n'), QChar(0x21B5));
    d.replace(QLatin1Char('\r'), QChar(0x21B5));
    return d;
}

QString formatTime(qint64 secs)
{
    if (secs <= 0) return QString();
    return QDateTime::fromSecsSinceEpoch(secs).toString(QStringLiteral("yyyy-MM-dd HH:mm"));
}

QString formatDuration(qint64 secs)
{
    if (secs < 0) secs = 0;
    return QString::asprintf("%02lld:%02lld:%02lld", secs / 3600, (secs / 60) % 60, secs % 60);
}

QString batchKey(qint64 batch, int index)
{
    return QString::number(batch) + QLatin1Char(':') + QString::number(index);
}

void prepareContextSelection(QTreeWidget *tree, const QPoint &pos)
{
    if (!tree) return;
    auto *item = tree->itemAt(pos);
    if (!item) {
        tree->clearSelection();
        return;
    }
    if (!item->isSelected()) {
        tree->clearSelection();
        item->setSelected(true);
        tree->setCurrentItem(item);
    }
}

void addShortcut(QWidget *target, const QKeySequence &seq, const std::function<void()> &fn)
{
    auto *sc = new QShortcut(seq, target);
    sc->setContext(Qt::WidgetWithChildrenShortcut);
    QObject::connect(sc, &QShortcut::activated, target, fn);
}

} // namespace

static QString humanSize(qint64 b) {
    if (b < 1024) return QString::number(b) + " B";
    double kb = b / 1024.0;
    if (kb < 1024) return QString::number(kb, 'f', 1) + " KB";
    double mb = kb / 1024.0;
    if (mb < 1024) return QString::number(mb, 'f', 1) + " MB";
    double gb = mb / 1024.0;
    return QString::number(gb, 'f', 1) + " GB";
}

QString SftpTab::formatSize(qint64 b) { return humanSize(b); }

QString SftpTab::remoteJoin(const QString &base, const QString &name)
{
    if (base == "/") return "/" + name;
    if (base.endsWith('/')) return base + name;
    if (base.isEmpty() || base == ".") return "./" + name;
    return base + "/" + name;
}

QString SftpTab::remoteParent(const QString &path)
{
    if (path == "/" || path == "." || path.isEmpty()) return path;
    QString trimmed = path;
    while (trimmed.endsWith('/') && trimmed.size() > 1) trimmed.chop(1);
    int pos = trimmed.lastIndexOf('/');
    if (pos < 0) return ".";
    if (pos == 0) return "/";
    return trimmed.left(pos);
}

QString SftpTab::remoteBaseName(const QString &path)
{
    QString trimmed = path;
    while (trimmed.endsWith('/') && trimmed.size() > 1) trimmed.chop(1);
    int pos = trimmed.lastIndexOf('/');
    return pos < 0 ? trimmed : trimmed.mid(pos + 1);
}

bool SftpTab::removeLocalRecursive(const QString &path)
{
    QFileInfo info(path);
    if (!info.exists() && !info.isSymLink()) return true;
    if (info.isDir() && !info.isSymLink()) {
        QDir d(path);
        return d.removeRecursively();
    }
    return QFile::remove(path);
}

SftpTab::SftpTab(AppController *controller, const QString &sessionId, QWidget *parent)
    : QWidget(parent)
    , m_controller(controller)
    , m_sessionId(sessionId)
    , m_connected(false)
    , m_showHidden(true)
    , m_localPath(QDir::homePath())
    , m_remotePath(".")
    , m_localTree(nullptr)
    , m_remoteTree(nullptr)
    , m_localPathEdit(nullptr)
    , m_remotePathEdit(nullptr)
    , m_localSummary(nullptr)
    , m_remoteSummary(nullptr)
    , m_remotePane(nullptr)
    , m_uploadBtn(nullptr)
    , m_downloadBtn(nullptr)
    , m_cancelBtn(nullptr)
    , m_statusLabel(nullptr)
    , m_bottomTabs(nullptr)
    , m_log(nullptr)
    , m_queueTree(nullptr)
    , m_failedTree(nullptr)
    , m_doneTree(nullptr)
    , m_activeBatches(0)
    , m_currentLabel(nullptr)
    , m_fileBar(nullptr)
    , m_totalBar(nullptr)
    , m_rateLabel(nullptr)
    , m_rate(0.0)
    , m_rateBatch(-1)
    , m_rateSampleMs(0)
    , m_rateSampleBytes(0)
{
    m_clock.start();

    auto *outer = new QVBoxLayout(this);
    outer->setContentsMargins(6, 6, 6, 6);
    outer->setSpacing(4);

    // ── Toolbar
    auto *toolbar = new QHBoxLayout();
    toolbar->setSpacing(4);
    auto makeToolButton = [this](const QString &text, const QIcon &icon, const QString &tip) {
        auto *b = new QToolButton(this);
        b->setText(text);
        b->setIcon(icon);
        b->setToolTip(tip);
        b->setToolButtonStyle(Qt::ToolButtonTextBesideIcon);
        b->setAutoRaise(true);
        return b;
    };
    m_uploadBtn = makeToolButton("Upload", themedIcon("go-next", QStyle::SP_ArrowRight),
        "Upload the selected local files and folders to the current remote folder");
    m_downloadBtn = makeToolButton("Download", themedIcon("go-previous", QStyle::SP_ArrowLeft),
        "Download the selected remote files and folders to the current local folder");
    m_cancelBtn = makeToolButton("Cancel transfers", themedIcon("process-stop", QStyle::SP_BrowserStop),
        "Stop the running transfer and clear the queue");
    auto *refreshBtn = makeToolButton("Refresh", themedIcon("view-refresh", QStyle::SP_BrowserReload),
        "Refresh both file lists (F5)");
    auto *hiddenBox = new QCheckBox("Show hidden files", this);
    hiddenBox->setChecked(m_showHidden);
    m_statusLabel = new QLabel("Connecting...", this);
    m_statusLabel->setAlignment(Qt::AlignRight | Qt::AlignVCenter);
    m_statusLabel->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Preferred);

    toolbar->addWidget(m_uploadBtn);
    toolbar->addWidget(m_downloadBtn);
    toolbar->addWidget(m_cancelBtn);
    toolbar->addSpacing(8);
    toolbar->addWidget(refreshBtn);
    toolbar->addSpacing(8);
    toolbar->addWidget(hiddenBox);
    toolbar->addWidget(m_statusLabel, 1);
    outer->addLayout(toolbar);

    // ── Panes over the bottom area
    auto *vsplit = new QSplitter(Qt::Vertical, this);
    auto *hsplit = new QSplitter(Qt::Horizontal, vsplit);
    hsplit->addWidget(buildPane(true));
    m_remotePane = buildPane(false);
    hsplit->addWidget(m_remotePane);
    hsplit->setStretchFactor(0, 1);
    hsplit->setStretchFactor(1, 1);
    hsplit->setChildrenCollapsible(false);
    vsplit->addWidget(hsplit);
    vsplit->addWidget(buildBottomArea());
    vsplit->setStretchFactor(0, 3);
    vsplit->setStretchFactor(1, 1);
    vsplit->setSizes({560, 220});
    vsplit->setChildrenCollapsible(false);
    outer->addWidget(vsplit, 1);

    // ── Progress strip
    auto *progress = new QHBoxLayout();
    progress->setSpacing(8);
    m_currentLabel = new QLabel("Idle", this);
    m_currentLabel->setMinimumWidth(200);
    m_currentLabel->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Preferred);
    m_fileBar = new QProgressBar(this);
    m_fileBar->setRange(0, 1000);
    m_fileBar->setFormat("File %p%");
    m_fileBar->setMaximumWidth(220);
    m_totalBar = new QProgressBar(this);
    m_totalBar->setRange(0, 1000);
    m_totalBar->setFormat("Total %p%");
    m_totalBar->setMaximumWidth(220);
    m_rateLabel = new QLabel(this);
    m_rateLabel->setMinimumWidth(160);
    progress->addWidget(m_currentLabel, 1);
    progress->addWidget(m_fileBar);
    progress->addWidget(m_totalBar);
    progress->addWidget(m_rateLabel);
    outer->addLayout(progress);

    connect(m_uploadBtn, &QToolButton::clicked, this, [this]() { uploadSelected(m_remotePath); });
    connect(m_downloadBtn, &QToolButton::clicked, this, [this]() { downloadSelected(m_localPath); });
    connect(m_cancelBtn, &QToolButton::clicked, this, [this]() { cancelTransfers(); });
    connect(refreshBtn, &QToolButton::clicked, this, [this]() { rebuildLocalList(); refreshRemote(); });
    connect(hiddenBox, &QCheckBox::toggled, this, [this](bool on) {
        m_showHidden = on;
        rebuildLocalList();
        populateRemoteList(m_remotePath, m_remoteEntries);
    });
    addShortcut(this, QKeySequence(Qt::Key_F5), [this]() { rebuildLocalList(); refreshRemote(); });

    resetProgress();
    rebuildLocalList();
    m_remotePane->setEnabled(false);
    updateActions();
    appendLog("info", "Opening SFTP session...");
}

QWidget *SftpTab::buildPane(bool isLocal)
{
    auto *w = new QWidget();
    auto *l = new QVBoxLayout(w);
    l->setContentsMargins(0, 0, 0, 0);
    l->setSpacing(3);

    auto *header = new QHBoxLayout();
    header->setSpacing(2);
    auto *siteLbl = new QLabel(isLocal ? "<b>Local site:</b>" : "<b>Remote site:</b>");
    auto *pathEdit = new QLineEdit();
    pathEdit->setClearButtonEnabled(false);
    auto mk = [w](const QIcon &icon, const QString &tip) {
        auto *b = new QToolButton(w);
        b->setIcon(icon);
        b->setToolTip(tip);
        b->setAutoRaise(true);
        return b;
    };
    auto *upBtn = mk(themedIcon("go-up", QStyle::SP_FileDialogToParent), "Parent folder (Backspace)");
    auto *homeBtn = mk(themedIcon("go-home", QStyle::SP_DirHomeIcon), "Home folder");
    auto *refreshBtn = mk(themedIcon("view-refresh", QStyle::SP_BrowserReload), "Refresh");
    auto *newDirBtn = mk(themedIcon("folder-new", QStyle::SP_FileDialogNewFolder), "Create folder");
    header->addWidget(siteLbl);
    header->addWidget(pathEdit, 1);
    header->addWidget(upBtn);
    header->addWidget(homeBtn);
    header->addWidget(refreshBtn);
    header->addWidget(newDirBtn);
    l->addLayout(header);

    auto *tree = new QTreeWidget();
    QStringList headers = {"Filename", "Filesize", "Filetype", "Last modified"};
    if (!isLocal) headers << "Permissions" << "Owner/Group";
    tree->setColumnCount(headers.size());
    tree->setHeaderLabels(headers);
    tree->setRootIsDecorated(false);
    tree->setAllColumnsShowFocus(true);
    tree->setUniformRowHeights(true);
    tree->setAlternatingRowColors(true);
    tree->setSelectionMode(QAbstractItemView::ExtendedSelection);
    tree->setContextMenuPolicy(Qt::CustomContextMenu);
    tree->setSortingEnabled(true);
    tree->sortByColumn(ColName, Qt::AscendingOrder);
    // Interactive columns with a roomy filename column; the last column
    // absorbs spare width and a horizontal scrollbar appears when needed.
    tree->header()->setStretchLastSection(true);
    tree->header()->setSectionResizeMode(QHeaderView::Interactive);
    const QFontMetrics fm = tree->fontMetrics();
    tree->setColumnWidth(ColName, fm.horizontalAdvance(QString(24, QLatin1Char('n'))) + 32);
    tree->setColumnWidth(ColSize, fm.horizontalAdvance("999.9 MB") + 16);
    tree->setColumnWidth(ColType, fm.horizontalAdvance("Plain text doc") + 16);
    tree->setColumnWidth(ColModified, fm.horizontalAdvance("2026-12-12 23:59") + 16);
    if (!isLocal) {
        tree->setColumnWidth(ColPerms, fm.horizontalAdvance("drwxr-xr-x") + 16);
        tree->setColumnWidth(ColOwner, fm.horizontalAdvance("1000 1000") + 16);
    }
    // Drag files between the panes; drops are handled in eventFilter().
    tree->setDragEnabled(true);
    tree->setDragDropMode(QAbstractItemView::DragDrop);
    tree->setDefaultDropAction(Qt::CopyAction);
    tree->viewport()->setAcceptDrops(true);
    tree->viewport()->installEventFilter(this);
    l->addWidget(tree, 1);

    auto *summary = new QLabel();
    summary->setEnabled(false);
    summary->setSizePolicy(QSizePolicy::Ignored, QSizePolicy::Preferred);
    l->addWidget(summary);

    if (isLocal) {
        m_localTree = tree;
        m_localPathEdit = pathEdit;
        m_localSummary = summary;
        connect(upBtn, &QToolButton::clicked, this, [this]() { navLocalUp(); });
        connect(homeBtn, &QToolButton::clicked, this, [this]() { navLocalTo(QDir::homePath()); });
        connect(refreshBtn, &QToolButton::clicked, this, [this]() { rebuildLocalList(); });
        connect(newDirBtn, &QToolButton::clicked, this, [this]() { doNewFolderLocal(); });
        connect(pathEdit, &QLineEdit::returnPressed, this, [this, pathEdit]() { navLocalTo(pathEdit->text()); });
        connect(tree, &QTreeWidget::itemActivated, this, [this](QTreeWidgetItem *item, int) { activateLocal(item); });
        connect(tree, &QWidget::customContextMenuRequested, this, [this](const QPoint &pos) { showLocalMenu(pos); });
        addShortcut(tree, QKeySequence(Qt::Key_Backspace), [this]() { navLocalUp(); });
        addShortcut(tree, QKeySequence::Delete, [this]() { doDeleteLocal(); });
        addShortcut(tree, QKeySequence(Qt::Key_F2), [this]() { doRenameLocal(); });
    } else {
        m_remoteTree = tree;
        m_remotePathEdit = pathEdit;
        m_remoteSummary = summary;
        connect(upBtn, &QToolButton::clicked, this, [this]() { navRemoteUp(); });
        connect(homeBtn, &QToolButton::clicked, this, [this]() { navRemoteTo(m_remoteHome.isEmpty() ? QString(".") : m_remoteHome); });
        connect(refreshBtn, &QToolButton::clicked, this, [this]() { refreshRemote(); });
        connect(newDirBtn, &QToolButton::clicked, this, [this]() { doNewFolderRemote(); });
        connect(pathEdit, &QLineEdit::returnPressed, this, [this, pathEdit]() { navRemoteTo(pathEdit->text()); });
        connect(tree, &QTreeWidget::itemActivated, this, [this](QTreeWidgetItem *item, int) { activateRemote(item); });
        connect(tree, &QWidget::customContextMenuRequested, this, [this](const QPoint &pos) { showRemoteMenu(pos); });
        addShortcut(tree, QKeySequence(Qt::Key_Backspace), [this]() { navRemoteUp(); });
        addShortcut(tree, QKeySequence::Delete, [this]() { doDeleteRemote(); });
        addShortcut(tree, QKeySequence(Qt::Key_F2), [this]() { doRenameRemote(); });
    }
    connect(tree, &QTreeWidget::itemSelectionChanged, this, [this, isLocal]() {
        updateSummary(isLocal);
        updateActions();
    });

    return w;
}

QTreeWidget *SftpTab::makeTransferList(bool withReason)
{
    auto *tree = new QTreeWidget();
    QStringList headers = {"Direction", "Local file", "Remote file", "Size", withReason ? "Reason" : "Status"};
    tree->setColumnCount(headers.size());
    tree->setHeaderLabels(headers);
    tree->setRootIsDecorated(false);
    tree->setUniformRowHeights(true);
    tree->setAllColumnsShowFocus(true);
    tree->setSelectionMode(QAbstractItemView::ExtendedSelection);
    tree->setContextMenuPolicy(Qt::CustomContextMenu);
    tree->header()->setStretchLastSection(true);
    tree->header()->setSectionResizeMode(TColLocal, QHeaderView::Interactive);
    tree->header()->setSectionResizeMode(TColRemote, QHeaderView::Interactive);
    tree->setColumnWidth(TColDirection, tree->fontMetrics().horizontalAdvance("\u2190 Download") + 20);
    tree->setColumnWidth(TColLocal, 320);
    tree->setColumnWidth(TColRemote, 320);
    tree->setColumnWidth(TColSize, 80);
    return tree;
}

QWidget *SftpTab::buildBottomArea()
{
    m_bottomTabs = new QTabWidget();
    m_bottomTabs->setDocumentMode(true);

    m_log = new QPlainTextEdit();
    m_log->setReadOnly(true);
    m_log->setMaximumBlockCount(5000);
    m_log->setLineWrapMode(QPlainTextEdit::NoWrap);
    QFont mono = QFontDatabase::systemFont(QFontDatabase::FixedFont);
    m_log->setFont(mono);

    m_queueTree = makeTransferList(false);
    m_failedTree = makeTransferList(true);
    m_doneTree = makeTransferList(false);

    m_bottomTabs->addTab(m_log, "Status");
    m_bottomTabs->addTab(m_queueTree, "Queued files");
    m_bottomTabs->addTab(m_failedTree, "Failed transfers");
    m_bottomTabs->addTab(m_doneTree, "Successful transfers");

    connect(m_failedTree, &QWidget::customContextMenuRequested, this, [this](const QPoint &pos) {
        QMenu menu(this);
        auto *retry = menu.addAction("Retry all failed transfers");
        auto *clear = menu.addAction("Clear list");
        retry->setEnabled(m_connected && m_failedTree->topLevelItemCount() > 0);
        QAction *chosen = menu.exec(m_failedTree->viewport()->mapToGlobal(pos));
        if (chosen == retry) retryFailed();
        else if (chosen == clear) { m_failedTree->clear(); updateTabTitles(); }
    });
    connect(m_doneTree, &QWidget::customContextMenuRequested, this, [this](const QPoint &pos) {
        QMenu menu(this);
        auto *clear = menu.addAction("Clear list");
        if (menu.exec(m_doneTree->viewport()->mapToGlobal(pos)) == clear) {
            m_doneTree->clear();
            updateTabTitles();
        }
    });
    connect(m_queueTree, &QWidget::customContextMenuRequested, this, [this](const QPoint &pos) {
        QMenu menu(this);
        auto *cancel = menu.addAction("Cancel all transfers");
        cancel->setEnabled(m_activeBatches > 0);
        if (menu.exec(m_queueTree->viewport()->mapToGlobal(pos)) == cancel) cancelTransfers();
    });

    updateTabTitles();
    return m_bottomTabs;
}

// ── Listing ──

void SftpTab::rebuildLocalList()
{
    QSet<QString> selected;
    for (const auto &e : selectedEntries(m_localTree)) selected.insert(e.name);

    m_localTree->setSortingEnabled(false);
    m_localTree->clear();
    m_localPathEdit->setText(m_localPath);

    QDir dir(m_localPath);
    if (!dir.exists()) {
        m_localSummary->setText("Folder not found");
        m_localTree->setSortingEnabled(true);
        return;
    }

    QDir::Filters filters = QDir::AllEntries | QDir::NoDotAndDotDot | QDir::System;
    if (m_showHidden) filters |= QDir::Hidden;
    const QFileInfoList entries = dir.entryInfoList(filters, QDir::DirsFirst | QDir::Name | QDir::IgnoreCase);

    QList<QTreeWidgetItem *> rows;
    if (!dir.isRoot()) {
        auto *up = new FileItem();
        up->setText(ColName, "..");
        up->setIcon(ColName, qApp->style()->standardIcon(QStyle::SP_FileDialogToParent));
        up->setData(0, NameRole, "..");
        up->setData(0, IsDirRole, true);
        up->setData(0, IsParentRole, true);
        up->setFlags(up->flags() & ~Qt::ItemIsDragEnabled);
        rows << up;
    }

    QIcon dirIcon = themedIcon("folder", QStyle::SP_DirIcon);
    QIcon dirLinkIcon = qApp->style()->standardIcon(QStyle::SP_DirLinkIcon);
    for (const QFileInfo &fi : entries) {
        auto *item = new FileItem();
        bool isDir = fi.isDir();
        item->setText(ColName, displayName(fi.fileName()));
        item->setData(0, NameRole, fi.fileName());
        item->setData(0, IsDirRole, isDir);
        item->setData(0, SizeRole, isDir ? qint64(-1) : fi.size());
        item->setData(0, MtimeRole, fi.lastModified().toSecsSinceEpoch());
        item->setText(ColModified, fi.lastModified().toString("yyyy-MM-dd HH:mm"));
        if (isDir) {
            item->setIcon(ColName, fi.isSymLink() ? dirLinkIcon : dirIcon);
            item->setText(ColType, fi.isSymLink() ? "Folder link" : "Folder");
        } else {
            TypeInfo t = typeInfoFor(fi.fileName());
            item->setIcon(ColName, t.icon);
            item->setText(ColType, t.description);
            item->setText(ColSize, humanSize(fi.size()));
            item->setTextAlignment(ColSize, Qt::AlignRight | Qt::AlignVCenter);
        }
        rows << item;
    }
    m_localTree->addTopLevelItems(rows);
    for (auto *row : rows) {
        if (selected.contains(row->data(0, NameRole).toString())) row->setSelected(true);
    }
    m_localTree->setSortingEnabled(true);
    updateSummary(true);
    updateActions();
}

void SftpTab::populateRemoteList(const QString &path, const QJsonArray &entries)
{
    bool samePath = (path == m_remotePath);
    QSet<QString> selected;
    if (samePath) {
        for (const auto &e : selectedEntries(m_remoteTree)) selected.insert(e.name);
    }

    m_remotePath = path;
    m_remoteEntries = entries;
    m_remotePathEdit->setText(m_remotePath);

    m_remoteTree->setSortingEnabled(false);
    m_remoteTree->clear();

    QList<QTreeWidgetItem *> rows;
    if (m_remotePath != "/") {
        auto *up = new FileItem();
        up->setText(ColName, "..");
        up->setIcon(ColName, qApp->style()->standardIcon(QStyle::SP_FileDialogToParent));
        up->setData(0, NameRole, "..");
        up->setData(0, IsDirRole, true);
        up->setData(0, IsParentRole, true);
        up->setFlags(up->flags() & ~Qt::ItemIsDragEnabled);
        rows << up;
    }

    QIcon dirIcon = themedIcon("folder", QStyle::SP_DirIcon);
    QIcon dirLinkIcon = qApp->style()->standardIcon(QStyle::SP_DirLinkIcon);
    for (const auto &v : entries) {
        QJsonObject o = v.toObject();
        QString name = o["name"].toString();
        if (!m_showHidden && name.startsWith('.')) continue;
        bool isDir = o["is_dir"].toBool();
        bool isLink = o["is_link"].toBool();
        qint64 size = (qint64)o["size"].toDouble();
        qint64 mtime = o["mtime"].isNull() ? 0 : (qint64)o["mtime"].toDouble();

        auto *item = new FileItem();
        item->setText(ColName, displayName(name));
        item->setData(0, NameRole, name);
        item->setData(0, IsDirRole, isDir);
        item->setData(0, SizeRole, isDir ? qint64(-1) : size);
        item->setData(0, MtimeRole, mtime);
        item->setText(ColModified, formatTime(mtime));
        item->setText(ColPerms, o["perms"].toString());
        item->setText(ColOwner, o["owner"].toString());
        if (isDir) {
            item->setIcon(ColName, isLink ? dirLinkIcon : dirIcon);
            item->setText(ColType, isLink ? "Folder link" : "Folder");
        } else {
            TypeInfo t = typeInfoFor(name);
            item->setIcon(ColName, t.icon);
            item->setText(ColType, isLink ? "Link" : t.description);
            item->setText(ColSize, humanSize(size));
            item->setTextAlignment(ColSize, Qt::AlignRight | Qt::AlignVCenter);
        }
        rows << item;
    }
    m_remoteTree->addTopLevelItems(rows);
    for (auto *row : rows) {
        if (selected.contains(row->data(0, NameRole).toString())) row->setSelected(true);
    }
    m_remoteTree->setSortingEnabled(true);
    updateSummary(false);
    updateActions();
}

void SftpTab::updateSummary(bool isLocal)
{
    QTreeWidget *tree = isLocal ? m_localTree : m_remoteTree;
    QLabel *label = isLocal ? m_localSummary : m_remoteSummary;
    if (!tree || !label) return;

    auto sel = tree->selectedItems();
    bool useSelection = false;
    for (auto *it : sel) {
        if (!it->data(0, IsParentRole).toBool()) { useSelection = true; break; }
    }

    int files = 0, dirs = 0;
    qint64 bytes = 0;
    auto count = [&](QTreeWidgetItem *it) {
        if (it->data(0, IsParentRole).toBool()) return;
        if (it->data(0, IsDirRole).toBool()) { dirs++; return; }
        files++;
        bytes += it->data(0, SizeRole).toLongLong();
    };
    if (useSelection) {
        for (auto *it : sel) count(it);
    } else {
        for (int i = 0; i < tree->topLevelItemCount(); ++i) count(tree->topLevelItem(i));
    }

    QString text = QString("%1%2 %3 and %4 %5. Total size: %6")
        .arg(useSelection ? "Selected " : "")
        .arg(files).arg(files == 1 ? "file" : "files")
        .arg(dirs).arg(dirs == 1 ? "folder" : "folders")
        .arg(humanSize(bytes));
    if (!isLocal && !m_connected) text = "Not connected";
    else if (!useSelection && files == 0 && dirs == 0) text = "Empty folder";
    label->setText(text);
}

QList<SftpTab::Entry> SftpTab::selectedEntries(QTreeWidget *tree) const
{
    QList<Entry> out;
    if (!tree) return out;
    auto items = tree->selectedItems();
    std::sort(items.begin(), items.end(), [tree](QTreeWidgetItem *a, QTreeWidgetItem *b) {
        return tree->indexOfTopLevelItem(a) < tree->indexOfTopLevelItem(b);
    });
    for (auto *item : items) {
        if (!item || item->data(0, IsParentRole).toBool()) continue;
        out << Entry{item->data(0, NameRole).toString(), item->data(0, IsDirRole).toBool()};
    }
    return out;
}

void SftpTab::updateActions()
{
    bool localSel = !selectedEntries(m_localTree).isEmpty();
    bool remoteSel = !selectedEntries(m_remoteTree).isEmpty();
    if (m_uploadBtn) m_uploadBtn->setEnabled(m_connected && localSel);
    if (m_downloadBtn) m_downloadBtn->setEnabled(m_connected && remoteSel);
    if (m_cancelBtn) m_cancelBtn->setEnabled(m_activeBatches > 0);
}

void SftpTab::updateTabTitles()
{
    if (!m_bottomTabs) return;
    int q = m_queueTree->topLevelItemCount();
    int f = m_failedTree->topLevelItemCount();
    int d = m_doneTree->topLevelItemCount();
    m_bottomTabs->setTabText(1, q ? QString("Queued files (%1)").arg(q) : QString("Queued files"));
    m_bottomTabs->setTabText(2, f ? QString("Failed transfers (%1)").arg(f) : QString("Failed transfers"));
    m_bottomTabs->setTabText(3, d ? QString("Successful transfers (%1)").arg(d) : QString("Successful transfers"));
}

// ── Log / status ──

void SftpTab::appendLog(const QString &level, const QString &msg)
{
    if (!m_log) return;
    // Status colours come from the desktop colour scheme (KDE's
    // ForegroundNegative/Neutral/Positive and the palette's link colour),
    // so the log matches Breeze light/dark or any custom scheme.
    auto schemeColor = [](const char *key, const QColor &fallback) {
        QSettings kde(QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation)
                          + "/kdeglobals", QSettings::IniFormat);
        QVariant v = kde.value(QStringLiteral("Colors:View/") + QLatin1String(key));
        QStringList parts = v.typeId() == QMetaType::QStringList
            ? v.toStringList() : v.toString().split(',');
        if (parts.size() >= 3) {
            QColor c(parts[0].trimmed().toInt(), parts[1].trimmed().toInt(), parts[2].trimmed().toInt());
            if (c.isValid()) return c;
        }
        return fallback;
    };
    QColor color = palette().color(QPalette::Text);
    QString tag = "Status:";
    if (level == "error") { color = schemeColor("ForegroundNegative", QColor(0xe0, 0x45, 0x3a)); tag = "Error:"; }
    else if (level == "warning") { color = schemeColor("ForegroundNeutral", QColor(0xd0, 0x8f, 0x00)); tag = "Warning:"; }
    else if (level == "success") { color = schemeColor("ForegroundPositive", QColor(0x3d, 0xaf, 0x5a)); tag = "Status:"; }
    else if (level == "command") { color = palette().color(QPalette::Link); tag = "Command:"; }

    QColor dim = palette().color(QPalette::PlaceholderText);
    QString html = QString("<span style='color:%1'>%2</span> "
                           "<span style='color:%3'>%4</span> "
                           "<span style='color:%3'>%5</span>")
        .arg(dim.name(),
             QDateTime::currentDateTime().toString("HH:mm:ss"),
             color.name(),
             tag.toHtmlEscaped(),
             msg.toHtmlEscaped());
    m_log->appendHtml(html);
}

void SftpTab::setStatus(const QString &msg)
{
    if (m_statusLabel) m_statusLabel->setText(msg);
}

void SftpTab::sendCmd(const QJsonObject &obj)
{
    QString json = QString::fromUtf8(QJsonDocument(obj).toJson(QJsonDocument::Compact));
    m_controller->send_sftp_command(m_sessionId, json);
}

// ── Events from the backend ──

void SftpTab::handleSftpEvent(const QString &type, const QJsonObject &event)
{
    if (type == "connected") {
        m_connected = true;
        m_remoteHome = event["home"].toString();
        m_remotePane->setEnabled(true);
        setStatus("Connected");
        navRemoteTo(m_remoteHome.isEmpty() ? QString(".") : m_remoteHome);
        updateActions();
    } else if (type == "dir_listing") {
        QString path = event["path"].toString();
        populateRemoteList(path, event["entries"].toArray());
        setStatus("Connected");
    } else if (type == "list_failed") {
        appendLog("error", event["message"].toString());
        m_remotePathEdit->setText(m_remotePath);
    } else if (type == "log") {
        appendLog(event["level"].toString(), event["message"].toString());
    } else if (type == "op_done") {
        refreshRemote();
    } else if (type == "batch_queued") {
        qint64 batch = (qint64)event["batch"].toDouble();
        QString direction = event["direction"].toString();
        bool up = direction == "upload";
        QJsonArray files = event["files"].toArray();
        m_batchDirection[batch] = direction;

        QList<QTreeWidgetItem *> rows;
        rows.reserve(files.size());
        for (int i = 0; i < files.size(); ++i) {
            QJsonObject f = files[i].toObject();
            auto *row = new QTreeWidgetItem();
            row->setText(TColDirection, up ? "→ Upload" : "← Download");
            row->setText(TColLocal, displayName(f["local"].toString()));
            row->setText(TColRemote, displayName(f["remote"].toString()));
            row->setData(TColLocal, Qt::UserRole, f["local"].toString());
            row->setData(TColRemote, Qt::UserRole, f["remote"].toString());
            row->setText(TColSize, humanSize((qint64)f["size"].toDouble()));
            row->setText(TColStatus, "Queued");
            row->setData(0, Qt::UserRole, direction);
            row->setData(0, Qt::UserRole + 1, (qint64)f["size"].toDouble());
            m_queueItems.insert(batchKey(batch, i), row);
            rows << row;
        }
        m_queueTree->addTopLevelItems(rows);
        qint64 total = (qint64)event["total"].toDouble();
        appendLog("info", QString("Queued %1 file(s), %2 to %3")
            .arg(files.size()).arg(humanSize(total), up ? "upload" : "download"));
        updateTabTitles();
    } else if (type == "file_started") {
        qint64 batch = (qint64)event["batch"].toDouble();
        int index = event["index"].toInt();
        if (auto *row = m_queueItems.value(batchKey(batch, index), nullptr)) {
            row->setText(TColStatus, "Transferring");
            bool up = row->data(0, Qt::UserRole).toString() == "upload";
            QString path = up ? row->text(TColLocal) : row->text(TColRemote);
            m_currentLabel->setText((up ? "Uploading " : "Downloading ") + QFileInfo(path).fileName());
            m_currentLabel->setToolTip(row->text(TColLocal) + "\n" + row->text(TColRemote));
            m_queueTree->scrollToItem(row);
        }
    } else if (type == "progress") {
        qint64 batch = (qint64)event["batch"].toDouble();
        int index = event["index"].toInt();
        qint64 bytes = (qint64)event["bytes"].toDouble();
        qint64 total = (qint64)event["total"].toDouble();
        qint64 batchBytes = (qint64)event["batch_bytes"].toDouble();
        qint64 batchTotal = (qint64)event["batch_total"].toDouble();
        m_fileBar->setValue(total > 0 ? int(bytes * 1000 / total) : 1000);
        m_totalBar->setValue(batchTotal > 0 ? int(batchBytes * 1000 / batchTotal) : 0);

        // Smoothed transfer rate over ~0.5 s windows (ignores time spent
        // waiting on a conflict prompt).
        qint64 now = m_clock.elapsed();
        if (batch != m_rateBatch || batchBytes < m_rateSampleBytes) {
            m_rateBatch = batch;
            m_rate = 0.0;
            m_rateSampleMs = now;
            m_rateSampleBytes = batchBytes;
        } else if (now - m_rateSampleMs >= 500) {
            double inst = (batchBytes - m_rateSampleBytes) * 1000.0 / (now - m_rateSampleMs);
            m_rate = m_rate <= 0.0 ? inst : 0.7 * m_rate + 0.3 * inst;
            m_rateSampleMs = now;
            m_rateSampleBytes = batchBytes;
        }
        if (m_rate > 0.0) {
            QString rateText = humanSize((qint64)m_rate) + "/s";
            if (batchTotal > batchBytes)
                rateText += ", " + formatDuration(qint64((batchTotal - batchBytes) / m_rate)) + " left";
            m_rateLabel->setText(rateText);
        }
        if (auto *row = m_queueItems.value(batchKey(batch, index), nullptr)) {
            int pct = total > 0 ? int(bytes * 100 / total) : 100;
            row->setText(TColStatus, QString("%1% (%2)").arg(pct).arg(humanSize(bytes)));
        }
    } else if (type == "file_finished") {
        qint64 batch = (qint64)event["batch"].toDouble();
        int index = event["index"].toInt();
        QString status = event["status"].toString();
        QString message = event["message"].toString();
        QTreeWidgetItem *row = m_queueItems.take(batchKey(batch, index));
        if (row) {
            int pos = m_queueTree->indexOfTopLevelItem(row);
            if (pos >= 0) m_queueTree->takeTopLevelItem(pos);
            if (status == "done") {
                row->setText(TColStatus, "Done");
                m_doneTree->addTopLevelItem(row);
            } else if (status == "failed") {
                row->setText(TColStatus, message);
                row->setToolTip(TColStatus, message);
                m_failedTree->addTopLevelItem(row);
            } else if (status == "skipped") {
                appendLog("info", "Skipped existing " +
                    (row->data(0, Qt::UserRole).toString() == "upload" ? row->text(TColRemote) : row->text(TColLocal)));
                delete row;
            } else {
                delete row;
            }
        }
        updateTabTitles();
    } else if (type == "batch_finished") {
        qint64 batch = (qint64)event["batch"].toDouble();
        // Remove any rows of this batch that never reported (safety net).
        const QString prefix = QString::number(batch) + QLatin1Char(':');
        for (auto it = m_queueItems.begin(); it != m_queueItems.end();) {
            if (it.key().startsWith(prefix)) {
                delete it.value();
                it = m_queueItems.erase(it);
            } else {
                ++it;
            }
        }
        bool up = event["direction"].toString() == "upload";
        qint64 bytes = (qint64)event["bytes"].toDouble();
        qint64 ms = (qint64)event["elapsed_ms"].toDouble();
        int failed = event["failed"].toInt();
        if (failed > 0) m_bottomTabs->setCurrentWidget(m_failedTree);
        QString avg = ms > 0 ? humanSize(qint64(bytes * 1000.0 / ms)) + "/s" : QString("-");
        appendLog(failed > 0 || event["cancelled"].toBool() ? "warning" : "success",
            QString("%1 %2 in %3 (average %4)")
                .arg(up ? "Uploaded" : "Downloaded", humanSize(bytes), formatDuration(ms / 1000), avg));
        m_batchDirection.remove(batch);
        m_activeBatches = qMax(0, m_activeBatches - 1);
        if (m_activeBatches == 0) resetProgress();
        if (up) refreshRemote(); else rebuildLocalList();
        updateTabTitles();
        updateActions();
    } else if (type == "error") {
        QString msg = event["message"].toString();
        appendLog("error", msg);
        if (!m_connected) setStatus("Connection failed");
        m_bottomTabs->setCurrentWidget(m_log);
    } else if (type == "conflict") {
        showConflictDialog(event);
    } else if (type == "disconnected") {
        m_connected = false;
        m_activeBatches = 0;
        for (auto *row : m_queueItems) delete row;
        m_queueItems.clear();
        resetProgress();
        setStatus("Disconnected");
        appendLog("error", "Disconnected from server");
        m_remotePane->setEnabled(false);
        updateSummary(false);
        updateTabTitles();
        updateActions();
    }
}

void SftpTab::resetProgress()
{
    m_fileBar->setValue(0);
    m_totalBar->setValue(0);
    m_currentLabel->setText(m_activeBatches > 0 ? "Scanning..." : "Idle");
    m_currentLabel->setToolTip(QString());
    m_rateLabel->clear();
    m_rate = 0.0;
    m_rateBatch = -1;
}

void SftpTab::showConflictDialog(const QJsonObject &event)
{
    bool up = event["direction"].toString() == "upload";
    QString source = event["source"].toString();
    QString target = event["target"].toString();
    auto describe = [](const QJsonValue &size, const QJsonValue &mtime) {
        QString s = humanSize((qint64)size.toDouble());
        if (!mtime.isNull()) s += ", modified " + formatTime((qint64)mtime.toDouble());
        return s;
    };

    // Non-modal-loop dialog: the transfer worker waits for our answer, while
    // the rest of the UI keeps processing events.
    auto *dlg = new QDialog(this);
    dlg->setAttribute(Qt::WA_DeleteOnClose);
    dlg->setWindowTitle("Target file already exists");
    dlg->setModal(true);
    auto *layout = new QVBoxLayout(dlg);

    auto *intro = new QLabel(QString("The %1 file already exists. What should happen?")
        .arg(up ? "remote" : "local"), dlg);
    intro->setWordWrap(true);
    layout->addWidget(intro);

    auto *grid = new QGridLayout();
    grid->addWidget(new QLabel("<b>Source:</b>", dlg), 0, 0, Qt::AlignTop);
    auto *srcLbl = new QLabel(source + "\n" + describe(event["source_size"], event["source_mtime"]), dlg);
    srcLbl->setTextInteractionFlags(Qt::TextSelectableByMouse);
    srcLbl->setWordWrap(true);
    grid->addWidget(srcLbl, 0, 1);
    grid->addWidget(new QLabel("<b>Target:</b>", dlg), 1, 0, Qt::AlignTop);
    auto *dstLbl = new QLabel(target + "\n" + describe(event["target_size"], event["target_mtime"]), dlg);
    dstLbl->setTextInteractionFlags(Qt::TextSelectableByMouse);
    dstLbl->setWordWrap(true);
    grid->addWidget(dstLbl, 1, 1);
    grid->setColumnStretch(1, 1);
    layout->addLayout(grid);

    auto *group = new QGroupBox("Action", dlg);
    auto *gl = new QVBoxLayout(group);
    auto *optOverwrite = new QRadioButton("Overwrite", group);
    auto *optNewer = new QRadioButton("Overwrite if source is newer", group);
    auto *optSkip = new QRadioButton("Skip", group);
    optOverwrite->setChecked(true);
    gl->addWidget(optOverwrite);
    gl->addWidget(optNewer);
    gl->addWidget(optSkip);
    layout->addWidget(group);

    auto *applyAll = new QCheckBox("Always use this action for the rest of this transfer", dlg);
    layout->addWidget(applyAll);

    auto *buttons = new QDialogButtonBox(dlg);
    auto *okBtn = buttons->addButton(QDialogButtonBox::Ok);
    auto *cancelBtn = buttons->addButton("Cancel transfer", QDialogButtonBox::RejectRole);
    okBtn->setDefault(true);
    layout->addWidget(buttons);

    auto answered = std::make_shared<bool>(false);
    auto respond = [this, answered](int choice, bool all) {
        if (*answered) return;
        *answered = true;
        m_controller->respond_sftp_conflict(m_sessionId, choice, all);
    };
    connect(okBtn, &QPushButton::clicked, dlg, [=]() {
        int choice = optOverwrite->isChecked() ? 1 : optNewer->isChecked() ? 2 : 0;
        respond(choice, applyAll->isChecked());
        dlg->accept();
    });
    connect(cancelBtn, &QPushButton::clicked, dlg, [=]() {
        respond(3, true);
        dlg->reject();
    });
    // Closing the window counts as "Cancel transfer" so the worker never hangs.
    connect(dlg, &QDialog::finished, this, [=](int) { respond(3, true); });

    dlg->resize(560, dlg->sizeHint().height());
    dlg->open();
}

// ── Navigation ──

void SftpTab::navLocalTo(const QString &path)
{
    QString expanded = path.trimmed();
    if (expanded.startsWith("~")) expanded = QDir::homePath() + expanded.mid(1);
    QDir d(expanded);
    if (expanded.isEmpty() || !d.exists()) {
        appendLog("error", "Local folder does not exist: " + path);
        m_localPathEdit->setText(m_localPath);
        return;
    }
    if (!d.isReadable()) {
        appendLog("error", "Permission denied: " + d.absolutePath());
        m_localPathEdit->setText(m_localPath);
        return;
    }
    m_localPath = d.absolutePath();
    m_localTree->clearSelection();
    rebuildLocalList();
}

void SftpTab::navLocalUp()
{
    QDir d(m_localPath);
    if (d.cdUp()) navLocalTo(d.absolutePath());
}

void SftpTab::navRemoteTo(const QString &path)
{
    if (!m_connected) return;
    QString p = path.trimmed();
    if (p.isEmpty()) p = ".";
    if (p.startsWith("~")) p = (m_remoteHome.isEmpty() ? QString(".") : m_remoteHome) + p.mid(1);
    QJsonObject o;
    o["type"] = "list_dir";
    o["path"] = p;
    sendCmd(o);
}

void SftpTab::navRemoteUp()
{
    navRemoteTo(remoteParent(m_remotePath));
}

void SftpTab::refreshRemote()
{
    navRemoteTo(m_remotePath);
}

void SftpTab::activateLocal(QTreeWidgetItem *item)
{
    if (!item) return;
    if (item->data(0, IsParentRole).toBool()) { navLocalUp(); return; }
    QString name = item->data(0, NameRole).toString();
    if (item->data(0, IsDirRole).toBool()) {
        navLocalTo(QDir(m_localPath).absoluteFilePath(name));
    } else if (m_connected) {
        // Double-clicking a file transfers it, like most FTP clients.
        uploadLocalPaths({QDir(m_localPath).absoluteFilePath(name)}, m_remotePath);
    }
}

void SftpTab::activateRemote(QTreeWidgetItem *item)
{
    if (!item || !m_connected) return;
    if (item->data(0, IsParentRole).toBool()) { navRemoteUp(); return; }
    QString name = item->data(0, NameRole).toString();
    if (item->data(0, IsDirRole).toBool()) {
        navRemoteTo(remoteJoin(m_remotePath, name));
    } else {
        downloadRemotePaths({remoteJoin(m_remotePath, name)}, m_localPath);
    }
}

// ── Transfers ──

void SftpTab::uploadSelected(const QString &remoteDir)
{
    QStringList paths;
    QDir dir(m_localPath);
    for (const auto &e : selectedEntries(m_localTree)) paths << dir.absoluteFilePath(e.name);
    uploadLocalPaths(paths, remoteDir);
}

void SftpTab::downloadSelected(const QString &localDir)
{
    QStringList paths;
    for (const auto &e : selectedEntries(m_remoteTree)) paths << remoteJoin(m_remotePath, e.name);
    downloadRemotePaths(paths, localDir);
}

void SftpTab::uploadLocalPaths(const QStringList &paths, const QString &remoteDir)
{
    if (!m_connected || paths.isEmpty()) return;
    QJsonArray items;
    for (const QString &p : paths) {
        QFileInfo fi(p);
        QString name = fi.fileName();
        if (name.isEmpty()) continue;
        QJsonObject it;
        it["local"] = fi.absoluteFilePath();
        it["remote"] = remoteJoin(remoteDir, name);
        items.append(it);
    }
    if (items.isEmpty()) return;
    QJsonObject o;
    o["type"] = "upload";
    o["items"] = items;
    sendCmd(o);
    m_activeBatches++;
    if (m_activeBatches == 1) resetProgress();
    appendLog("command", QString("Upload %1 item(s) to %2").arg(items.size()).arg(remoteDir));
    m_bottomTabs->setCurrentWidget(m_queueTree);
    updateActions();
}

void SftpTab::downloadRemotePaths(const QStringList &paths, const QString &localDir)
{
    if (!m_connected || paths.isEmpty()) return;
    QJsonArray items;
    QDir dir(localDir);
    for (const QString &p : paths) {
        QString name = remoteBaseName(p);
        if (name.isEmpty() || name == "/" || name == "." || name == "..") continue;
        QJsonObject it;
        it["remote"] = p;
        it["local"] = dir.absoluteFilePath(name);
        items.append(it);
    }
    if (items.isEmpty()) return;
    QJsonObject o;
    o["type"] = "download";
    o["items"] = items;
    sendCmd(o);
    m_activeBatches++;
    if (m_activeBatches == 1) resetProgress();
    appendLog("command", QString("Download %1 item(s) to %2").arg(items.size()).arg(localDir));
    m_bottomTabs->setCurrentWidget(m_queueTree);
    updateActions();
}

void SftpTab::retryFailed()
{
    if (!m_connected) return;
    QJsonArray ups, downs;
    for (int i = 0; i < m_failedTree->topLevelItemCount(); ++i) {
        auto *row = m_failedTree->topLevelItem(i);
        QJsonObject it;
        it["local"] = row->data(TColLocal, Qt::UserRole).toString();
        it["remote"] = row->data(TColRemote, Qt::UserRole).toString();
        (row->data(0, Qt::UserRole).toString() == "upload" ? ups : downs).append(it);
    }
    m_failedTree->clear();
    updateTabTitles();
    for (int pass = 0; pass < 2; ++pass) {
        QJsonArray &items = pass == 0 ? ups : downs;
        if (items.isEmpty()) continue;
        QJsonObject o;
        o["type"] = pass == 0 ? "upload" : "download";
        o["items"] = items;
        sendCmd(o);
        m_activeBatches++;
        appendLog("command", QString("Retry %1 failed %2(s)").arg(items.size()).arg(pass == 0 ? "upload" : "download"));
    }
    m_bottomTabs->setCurrentWidget(m_queueTree);
    updateActions();
}

void SftpTab::cancelTransfers()
{
    if (m_activeBatches == 0) return;
    m_controller->cancel_sftp_transfers(m_sessionId);
    appendLog("warning", "Cancelling transfers...");
    m_currentLabel->setText("Cancelling...");
}

// ── Drag and drop between panes ──

bool SftpTab::eventFilter(QObject *obj, QEvent *event)
{
    bool toRemote = m_remoteTree && obj == m_remoteTree->viewport();
    bool toLocal = m_localTree && obj == m_localTree->viewport();
    if (!toRemote && !toLocal) return QWidget::eventFilter(obj, event);

    switch (event->type()) {
    case QEvent::DragEnter:
    case QEvent::DragMove: {
        auto *de = static_cast<QDragMoveEvent *>(event);
        bool ok = false;
        if (toRemote)
            ok = m_connected && (de->source() == m_localTree ||
                                 (!de->source() && de->mimeData()->hasUrls()));
        else
            ok = m_connected && de->source() == m_remoteTree;
        if (ok) {
            de->setDropAction(Qt::CopyAction);
            de->accept();
        } else {
            de->ignore();
        }
        return true;
    }
    case QEvent::Drop: {
        auto *de = static_cast<QDropEvent *>(event);
        QTreeWidget *tree = toRemote ? m_remoteTree : m_localTree;
        QTreeWidgetItem *target = tree->itemAt(de->position().toPoint());
        QString sub;
        bool parentDir = false;
        if (target && target->data(0, IsParentRole).toBool()) parentDir = true;
        else if (target && target->data(0, IsDirRole).toBool() && !target->isSelected())
            sub = target->data(0, NameRole).toString();

        if (toRemote) {
            QString dir = parentDir ? remoteParent(m_remotePath)
                        : sub.isEmpty() ? m_remotePath : remoteJoin(m_remotePath, sub);
            if (de->source() == m_localTree) {
                uploadSelected(dir);
            } else if (de->mimeData()->hasUrls()) {
                QStringList paths;
                for (const QUrl &u : de->mimeData()->urls())
                    if (u.isLocalFile()) paths << u.toLocalFile();
                uploadLocalPaths(paths, dir);
            }
        } else if (de->source() == m_remoteTree) {
            QDir base(m_localPath);
            QString dir = m_localPath;
            if (parentDir) { if (base.cdUp()) dir = base.absolutePath(); }
            else if (!sub.isEmpty()) dir = base.absoluteFilePath(sub);
            downloadSelected(dir);
        }
        de->setDropAction(Qt::CopyAction);
        de->accept();
        return true;
    }
    default:
        break;
    }
    return QWidget::eventFilter(obj, event);
}

// ── Context menus ──

void SftpTab::showLocalMenu(const QPoint &pos)
{
    prepareContextSelection(m_localTree, pos);
    auto sel = selectedEntries(m_localTree);

    QMenu menu(this);
    auto *uploadAct = menu.addAction(themedIcon("go-next", QStyle::SP_ArrowRight), "Upload");
    auto *openAct = menu.addAction("Open folder");
    menu.addSeparator();
    auto *mkdirAct = menu.addAction(themedIcon("folder-new", QStyle::SP_FileDialogNewFolder), "Create folder");
    auto *renameAct = menu.addAction("Rename");
    auto *deleteAct = menu.addAction(themedIcon("edit-delete", QStyle::SP_TrashIcon), "Delete");
    menu.addSeparator();
    auto *refreshAct = menu.addAction(themedIcon("view-refresh", QStyle::SP_BrowserReload), "Refresh");

    uploadAct->setEnabled(m_connected && !sel.isEmpty());
    openAct->setEnabled(sel.size() == 1 && sel.first().isDir);
    renameAct->setEnabled(sel.size() == 1);
    deleteAct->setEnabled(!sel.isEmpty());

    QAction *chosen = menu.exec(m_localTree->viewport()->mapToGlobal(pos));
    if (chosen == uploadAct) uploadSelected(m_remotePath);
    else if (chosen == openAct) navLocalTo(QDir(m_localPath).absoluteFilePath(sel.first().name));
    else if (chosen == mkdirAct) doNewFolderLocal();
    else if (chosen == renameAct) doRenameLocal();
    else if (chosen == deleteAct) doDeleteLocal();
    else if (chosen == refreshAct) rebuildLocalList();
}

void SftpTab::showRemoteMenu(const QPoint &pos)
{
    if (!m_connected) return;
    prepareContextSelection(m_remoteTree, pos);
    auto sel = selectedEntries(m_remoteTree);

    QMenu menu(this);
    auto *downloadAct = menu.addAction(themedIcon("go-previous", QStyle::SP_ArrowLeft), "Download");
    auto *openAct = menu.addAction("Open folder");
    menu.addSeparator();
    auto *mkdirAct = menu.addAction(themedIcon("folder-new", QStyle::SP_FileDialogNewFolder), "Create folder");
    auto *renameAct = menu.addAction("Rename");
    auto *deleteAct = menu.addAction(themedIcon("edit-delete", QStyle::SP_TrashIcon), "Delete");
    menu.addSeparator();
    auto *copyAct = menu.addAction(themedIcon("edit-copy", QStyle::SP_FileIcon), "Copy path to clipboard");
    auto *refreshAct = menu.addAction(themedIcon("view-refresh", QStyle::SP_BrowserReload), "Refresh");

    downloadAct->setEnabled(!sel.isEmpty());
    openAct->setEnabled(sel.size() == 1 && sel.first().isDir);
    renameAct->setEnabled(sel.size() == 1);
    deleteAct->setEnabled(!sel.isEmpty());

    QAction *chosen = menu.exec(m_remoteTree->viewport()->mapToGlobal(pos));
    if (chosen == downloadAct) downloadSelected(m_localPath);
    else if (chosen == openAct) navRemoteTo(remoteJoin(m_remotePath, sel.first().name));
    else if (chosen == mkdirAct) doNewFolderRemote();
    else if (chosen == renameAct) doRenameRemote();
    else if (chosen == deleteAct) doDeleteRemote();
    else if (chosen == copyAct) {
        QStringList paths;
        for (const auto &e : sel) paths << remoteJoin(m_remotePath, e.name);
        if (paths.isEmpty()) paths << m_remotePath;
        QApplication::clipboard()->setText(paths.join('\n'));
    }
    else if (chosen == refreshAct) refreshRemote();
}

// ── File operations ──

void SftpTab::doDeleteLocal()
{
    auto sel = selectedEntries(m_localTree);
    if (sel.isEmpty()) return;

    QDir dir(m_localPath);
    QString prompt = sel.size() == 1
        ? "Delete '" + dir.absoluteFilePath(sel.first().name) + "'" +
          (sel.first().isDir ? " and everything in it?" : "?") + "\n\nThis cannot be undone."
        : QString("Delete %1 selected local items, including folder contents?\n\nThis cannot be undone.").arg(sel.size());
    if (QMessageBox::question(this, "Delete local files", prompt,
            QMessageBox::Yes | QMessageBox::No, QMessageBox::No) != QMessageBox::Yes)
        return;

    for (const auto &e : sel) {
        QString full = dir.absoluteFilePath(e.name);
        if (removeLocalRecursive(full)) appendLog("info", "Deleted " + full);
        else appendLog("error", "Failed to delete " + full);
    }
    rebuildLocalList();
}

void SftpTab::doDeleteRemote()
{
    if (!m_connected) return;
    auto sel = selectedEntries(m_remoteTree);
    if (sel.isEmpty()) return;

    QString prompt = sel.size() == 1
        ? "Delete '" + remoteJoin(m_remotePath, sel.first().name) + "' on the server" +
          (sel.first().isDir ? ", including everything in it?" : "?") + "\n\nThis cannot be undone."
        : QString("Delete %1 selected remote items, including folder contents?\n\nThis cannot be undone.").arg(sel.size());
    if (QMessageBox::question(this, "Delete remote files", prompt,
            QMessageBox::Yes | QMessageBox::No, QMessageBox::No) != QMessageBox::Yes)
        return;

    QJsonArray paths;
    for (const auto &e : sel) paths.append(remoteJoin(m_remotePath, e.name));
    QJsonObject o;
    o["type"] = "remove";
    o["paths"] = paths;
    sendCmd(o);
    appendLog("command", QString("Delete %1 remote item(s)").arg(paths.size()));
}

void SftpTab::doNewFolderLocal()
{
    bool ok = false;
    QString name = QInputDialog::getText(this, "Create folder", "Folder name:",
        QLineEdit::Normal, QString(), &ok).trimmed();
    if (!ok || name.isEmpty()) return;
    QDir d(m_localPath);
    if (!d.mkpath(name)) appendLog("error", "Failed to create folder " + d.absoluteFilePath(name));
    rebuildLocalList();
}

void SftpTab::doNewFolderRemote()
{
    if (!m_connected) return;
    bool ok = false;
    QString name = QInputDialog::getText(this, "Create remote folder", "Folder name:",
        QLineEdit::Normal, QString(), &ok).trimmed();
    if (!ok || name.isEmpty()) return;
    QJsonObject o;
    o["type"] = "mkdir";
    o["path"] = name.startsWith('/') ? name : remoteJoin(m_remotePath, name);
    sendCmd(o);
}

void SftpTab::doRenameLocal()
{
    auto sel = selectedEntries(m_localTree);
    if (sel.size() != 1) return;
    QString oldName = sel.first().name;
    bool ok = false;
    QString newName = QInputDialog::getText(this, "Rename", "New name:",
        QLineEdit::Normal, oldName, &ok).trimmed();
    if (!ok || newName.isEmpty() || newName == oldName) return;
    QDir d(m_localPath);
    if (!d.rename(oldName, newName)) appendLog("error", "Failed to rename " + oldName);
    rebuildLocalList();
}

void SftpTab::doRenameRemote()
{
    if (!m_connected) return;
    auto sel = selectedEntries(m_remoteTree);
    if (sel.size() != 1) return;
    QString oldName = sel.first().name;
    bool ok = false;
    QString newName = QInputDialog::getText(this, "Rename", "New name:",
        QLineEdit::Normal, oldName, &ok).trimmed();
    if (!ok || newName.isEmpty() || newName == oldName) return;
    QJsonObject o;
    o["type"] = "rename";
    o["from"] = remoteJoin(m_remotePath, oldName);
    o["to"] = newName.startsWith('/') ? newName : remoteJoin(m_remotePath, newName);
    sendCmd(o);
}

// ─────────────────────────── MainWindow ────────────────────────────

MainWindow::MainWindow(QWidget *parent)
    : QMainWindow(parent)
    , m_controller(new AppController(this))
    , m_splitter(nullptr)
    , m_tabWidget(nullptr)
    , m_connectionList(nullptr)
    , m_searchBox(nullptr)
    , m_pollTimer(nullptr)
{
    m_controller->initialize();
    setupUi();
    setupStyleSheet();
    applyAppFont();
    refreshConnectionList();

    m_pollTimer = new QTimer(this);
    connect(m_pollTimer, &QTimer::timeout, this, &MainWindow::onPollEvents);
    m_pollTimer->start(16);
}

MainWindow::~MainWindow() {}

void MainWindow::setupUi()
{
    setWindowTitle("krustyssh");
    resize(1400, 900);

    auto *central = new QWidget(this);
    setCentralWidget(central);

    m_splitter = new QSplitter(Qt::Horizontal, central);

    auto *centralLayout = new QHBoxLayout(central);
    centralLayout->setContentsMargins(0, 0, 0, 0);
    centralLayout->addWidget(m_splitter);

    auto *sidebar = new QWidget();
    sidebar->setMinimumWidth(336);
    sidebar->setMaximumWidth(364);
    setupSidebar();

    auto *sidebarLayout = new QVBoxLayout(sidebar);
    sidebarLayout->setContentsMargins(8, 8, 8, 8);
    sidebarLayout->setSpacing(6);

    auto *headerRow = new QHBoxLayout();
    auto *headerLabel = new QLabel("Connections");
    headerLabel->setStyleSheet("font-size: 18px; font-weight: bold;");
    auto *addBtn = new QPushButton("+");
    addBtn->setFixedSize(32, 32);
    addBtn->setProperty("primary", true);
    connect(addBtn, &QPushButton::clicked, this, &MainWindow::onAddConnection);
    headerRow->addWidget(headerLabel);
    headerRow->addStretch();
    headerRow->addWidget(addBtn);
    sidebarLayout->addLayout(headerRow);

    m_searchBox = new QLineEdit();
    m_searchBox->setPlaceholderText("Search connections...");
    connect(m_searchBox, &QLineEdit::textChanged, this, &MainWindow::onSearchChanged);
    sidebarLayout->addWidget(m_searchBox);

    m_connectionList = new QListWidget();
    m_connectionList->setVerticalScrollMode(QAbstractItemView::ScrollPerPixel);
    sidebarLayout->addWidget(m_connectionList, 1);

    auto *bottomRow1 = new QHBoxLayout();
    auto *keyMgrBtn = new QPushButton("Key Manager");
    auto *prefsBtn = new QPushButton("Preferences");
    connect(keyMgrBtn, &QPushButton::clicked, this, &MainWindow::onKeyManager);
    connect(prefsBtn, &QPushButton::clicked, this, &MainWindow::onPreferences);
    bottomRow1->addWidget(keyMgrBtn);
    bottomRow1->addWidget(prefsBtn);
    sidebarLayout->addLayout(bottomRow1);

    auto *bottomRow2 = new QHBoxLayout();
    auto *backupBtn = new QPushButton("Backup\nConnections");
    auto *restoreBtn = new QPushButton("Restore\nConnections");
    backupBtn->setMinimumHeight(48);
    restoreBtn->setMinimumHeight(48);
    connect(backupBtn, &QPushButton::clicked, this, &MainWindow::onBackupConnections);
    connect(restoreBtn, &QPushButton::clicked, this, &MainWindow::onRestoreConnections);
    bottomRow2->addWidget(backupBtn);
    bottomRow2->addWidget(restoreBtn);
    sidebarLayout->addLayout(bottomRow2);

    m_tabWidget = new QTabWidget();
    m_tabWidget->setTabsClosable(true);
    m_tabWidget->setMovable(true);
    connect(m_tabWidget, &QTabWidget::tabCloseRequested, this, &MainWindow::onTabCloseRequested);

    auto *emptyLabel = new QLabel("No active sessions.\nConnect to a server using the sidebar.");
    emptyLabel->setAlignment(Qt::AlignCenter);
    emptyLabel->setProperty("muted", true);
    emptyLabel->setStyleSheet("font-size: 14px;");
    emptyLabel->setProperty("muted", true);

    m_splitter->addWidget(sidebar);
    m_splitter->addWidget(m_tabWidget);
    m_splitter->setStretchFactor(0, 0);
    m_splitter->setStretchFactor(1, 1);
}

void MainWindow::setupSidebar() {}

void MainWindow::setupStyleSheet()
{
    qApp->setStyleSheet(APP_STYLESHEET);
}

void MainWindow::applyAppFont()
{
    QString family = m_controller->get_setting("app_font_family");
    QString sizeStr = m_controller->get_setting("app_font_size");
    if (family.isEmpty()) family = "Sans";
    int size = sizeStr.toInt();
    if (size <= 0) size = 14;
    QFont f(family, size);
    qApp->setFont(f);
}

void MainWindow::refreshConnectionList()
{
    m_connectionList->clear();
    QString filter = m_searchBox ? m_searchBox->text() : QString();
    int count = m_controller->filter_connections(filter);

    int nameSize = m_controller->get_setting("connection_name_font_size").toInt();
    if (nameSize <= 0) nameSize = 16;
    int subSize = m_controller->get_setting("connection_subtitle_font_size").toInt();
    if (subSize <= 0) subSize = 10;

    for (int i = 0; i < count; ++i) {
        QString name = m_controller->get_filtered_name(i);
        QString subtitle = m_controller->get_filtered_subtitle(i);
        int realIndex = m_controller->get_filtered_real_index(i);

        auto *itemWidget = new QWidget();
        auto *layout = new QVBoxLayout(itemWidget);
        layout->setContentsMargins(4, 4, 4, 4);
        layout->setSpacing(2);

        auto *nameLabel = new QLabel(name);
        nameLabel->setStyleSheet(QString("font-size: %1px; font-weight: bold;").arg(nameSize));

        auto *subtitleLabel = new QLabel(subtitle);
        subtitleLabel->setStyleSheet(QString("font-size: %1px;").arg(subSize));

        auto *buttonRow = new QHBoxLayout();
        buttonRow->setSpacing(2);
        // Icon-only action buttons that follow the system icon theme.
        // Each name list is tried in order so non-KDE themes still get an icon;
        // if none resolves, a simple drawn icon is used instead.
        auto makeAction = [itemWidget, this](const QString &label, const QStringList &iconNames,
                                             ActionGlyph glyph) {
            auto *b = new QToolButton(itemWidget);
            QIcon icon;
            for (const QString &n : iconNames) {
                icon = QIcon::fromTheme(n);
                if (!icon.isNull()) break;
            }
            if (icon.isNull()) icon = drawnActionIcon(glyph);
            b->setIcon(icon);
            b->setIconSize(QSize(20, 20));
            b->setToolButtonStyle(Qt::ToolButtonIconOnly);
            b->setAutoRaise(true);
            b->setCursor(Qt::PointingHandCursor);
            b->setToolTip(label);
            b->setAccessibleName(label);
            // MainWindow::eventFilter shows the tooltip above the button.
            b->setProperty("tipAbove", true);
            b->installEventFilter(this);
            return b;
        };
        auto *sshBtn = makeAction("SSH", {"utilities-terminal", "terminal"}, ActionGlyph::Terminal);
        auto *sftpBtn = makeAction("SFTP", {"text-x-generic", "document-new"}, ActionGlyph::File);
        auto *editBtn = makeAction("Edit", {"document-edit", "edit-entry"}, ActionGlyph::Edit);
        auto *delBtn = makeAction("Delete", {"edit-delete", "user-trash"}, ActionGlyph::Trash);

        connect(sshBtn, &QToolButton::clicked, this, [this, realIndex]() { onConnectSsh(realIndex); });
        connect(sftpBtn, &QToolButton::clicked, this, [this, realIndex]() { onConnectSftp(realIndex); });
        connect(editBtn, &QToolButton::clicked, this, [this, realIndex]() { onEditConnection(realIndex); });
        connect(delBtn, &QToolButton::clicked, this, [this, realIndex]() { onDeleteConnection(realIndex); });

        buttonRow->addWidget(sshBtn);
        buttonRow->addWidget(sftpBtn);
        buttonRow->addWidget(editBtn);
        buttonRow->addWidget(delBtn);
        buttonRow->addStretch();

        layout->addWidget(nameLabel);
        layout->addWidget(subtitleLabel);
        layout->addLayout(buttonRow);

        auto *item = new QListWidgetItem();
        item->setSizeHint(itemWidget->sizeHint() + QSize(0, 16));
        m_connectionList->addItem(item);
        m_connectionList->setItemWidget(item, itemWidget);
    }
}

void MainWindow::onAddConnection()
{
    showConnectionDialog(-1);
}

void MainWindow::showPasswordDialog(int connIndex, bool isSftp)
{
    QString password;
    QString keyPassphrase;

    bool needsPassword = m_controller->connection_needs_password(connIndex);
    bool needsKeyPassphrase = m_controller->connection_needs_key_passphrase(connIndex);

    if (needsPassword) {
        bool ok = false;
        password = QInputDialog::getText(this, "SSH Password",
            "Enter password:", QLineEdit::Password, QString(), &ok);
        if (!ok) return;
    }

    if (needsKeyPassphrase) {
        bool ok = false;
        keyPassphrase = QInputDialog::getText(this, "Key Passphrase",
            "Enter key passphrase:", QLineEdit::Password, QString(), &ok);
        if (!ok) return;
    }

    QString connName = m_controller->get_connection_name(connIndex);

    if (isSftp) {
        QString result = m_controller->start_sftp_session(connIndex, password, keyPassphrase);
        if (result.startsWith("ERROR:")) {
            QMessageBox::critical(this, "SFTP Error", result.mid(6));
        } else {
            addSftpTab(result, "SFTP: " + connName);
        }
    } else {
        QString result = m_controller->start_ssh_session(connIndex, password, keyPassphrase);
        if (result.startsWith("ERROR:")) {
            QMessageBox::critical(this, "SSH Error", result.mid(6));
        } else {
            addTerminalTab(result, connName);
        }
    }
}

void MainWindow::onConnectSsh(int index)
{
    showPasswordDialog(index, false);
}

void MainWindow::onConnectSftp(int index)
{
    showPasswordDialog(index, true);
}

void MainWindow::onEditConnection(int index)
{
    showConnectionDialog(index);
}

// ───────────────────── Port forward editing ─────────────────────

namespace {

bool isLoopbackHost(const QString &host)
{
    QString h = host.trimmed().toLower();
    return h.isEmpty() || h == "localhost" || h == "::1" || h.startsWith("127.");
}

QString forwardListen(const QJsonObject &f)
{
    return f["local_host"].toString() + ":" + QString::number(f["local_port"].toInt());
}

QString forwardTarget(const QJsonObject &f)
{
    return f["remote_host"].toString() + ":" + QString::number(f["remote_port"].toInt());
}

// Show the add/edit dialog for one local forward. Returns false on cancel.
bool editForwardDialog(QWidget *parent, QJsonObject &fwd, bool isNew)
{
    QDialog dlg(parent);
    dlg.setWindowTitle(isNew ? "Add Port Forward" : "Edit Port Forward");
    dlg.setModal(true);

    auto *layout = new QVBoxLayout(&dlg);
    auto *form = new QFormLayout();
    layout->addLayout(form);

    auto *nameEdit = new QLineEdit(fwd["name"].toString());
    nameEdit->setPlaceholderText("Optional, e.g. Web admin");
    form->addRow("Name:", nameEdit);

    auto *bindEdit = new QLineEdit(fwd["local_host"].toString("127.0.0.1"));
    bindEdit->setToolTip("Address on this computer to listen on. 127.0.0.1 keeps the forward private to this computer.");
    form->addRow("Listen address:", bindEdit);

    auto *localPort = new QSpinBox();
    localPort->setRange(1, 65535);
    localPort->setValue(fwd["local_port"].toInt(8080));
    form->addRow("Local port:", localPort);

    auto *remoteHost = new QLineEdit(fwd["remote_host"].toString("localhost"));
    remoteHost->setToolTip("Host to connect to, as seen from the SSH server. localhost means the server itself.");
    form->addRow("Destination host:", remoteHost);

    auto *remotePort = new QSpinBox();
    remotePort->setRange(1, 65535);
    remotePort->setValue(fwd["remote_port"].toInt(80));
    form->addRow("Destination port:", remotePort);

    auto *enabled = new QCheckBox("Start when connecting");
    enabled->setChecked(fwd.contains("enabled") ? fwd["enabled"].toBool() : true);
    form->addRow(QString(), enabled);

    auto *summary = new QLabel();
    summary->setWordWrap(true);
    summary->setForegroundRole(QPalette::PlaceholderText);
    layout->addWidget(summary);

    auto updateSummary = [=]() {
        QString bind = bindEdit->text().trimmed();
        if (bind.isEmpty()) bind = "127.0.0.1";
        QString host = remoteHost->text().trimmed();
        if (host.isEmpty()) host = "?";
        QString text = QString("Connections to %1:%2 on this computer go through the SSH server to %3:%4.")
            .arg(bind).arg(localPort->value()).arg(host).arg(remotePort->value());
        if (!isLoopbackHost(bind))
            text += "\nThis address is reachable from your network, not just this computer.";
        summary->setText(text);
    };
    QObject::connect(bindEdit, &QLineEdit::textChanged, &dlg, updateSummary);
    QObject::connect(remoteHost, &QLineEdit::textChanged, &dlg, updateSummary);
    QObject::connect(localPort, QOverload<int>::of(&QSpinBox::valueChanged), &dlg, updateSummary);
    QObject::connect(remotePort, QOverload<int>::of(&QSpinBox::valueChanged), &dlg, updateSummary);
    updateSummary();

    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
    layout->addWidget(buttons);
    QObject::connect(buttons, &QDialogButtonBox::accepted, &dlg, [&]() {
        if (remoteHost->text().trimmed().isEmpty()) {
            QMessageBox::warning(&dlg, "Port Forward", "Enter a destination host.");
            return;
        }
        dlg.accept();
    });
    QObject::connect(buttons, &QDialogButtonBox::rejected, &dlg, &QDialog::reject);

    if (dlg.exec() != QDialog::Accepted) return false;

    QString bind = bindEdit->text().trimmed();
    fwd["name"] = nameEdit->text().trimmed();
    fwd["local_host"] = bind.isEmpty() ? QString("127.0.0.1") : bind;
    fwd["local_port"] = localPort->value();
    fwd["remote_host"] = remoteHost->text().trimmed();
    fwd["remote_port"] = remotePort->value();
    fwd["enabled"] = enabled->isChecked();
    return true;
}

// Fill (or refresh) a row of the forwards list from its JSON object.
void setForwardRow(QTreeWidgetItem *item, const QJsonObject &f)
{
    QString name = f["name"].toString();
    item->setText(0, name.isEmpty() ? QString("(unnamed)") : name);
    item->setText(1, forwardListen(f));
    item->setText(2, forwardTarget(f));
    item->setFlags(item->flags() | Qt::ItemIsUserCheckable);
    item->setCheckState(0, f["enabled"].toBool(true) ? Qt::Checked : Qt::Unchecked);
    item->setToolTip(0, "Checked forwards start when you connect");
    item->setData(0, Qt::UserRole, f.toVariantMap());
}

QJsonObject forwardFromRow(const QTreeWidgetItem *item)
{
    QJsonObject f = QJsonObject::fromVariantMap(item->data(0, Qt::UserRole).toMap());
    f["enabled"] = item->checkState(0) == Qt::Checked;
    return f;
}

} // namespace

void MainWindow::showConnectionDialog(int editIndex)
{
    bool isEdit = (editIndex >= 0);
    auto *dlg = new QDialog(this);
    dlg->setWindowTitle(isEdit ? "Edit Connection" : "Add Connection");
    dlg->resize(560, 560);
    dlg->setModal(true);

    auto *form = new QGridLayout(dlg);
    int row = 0;

    form->addWidget(new QLabel("Connection Name:"), row, 0);
    auto *nameEdit = new QLineEdit();
    form->addWidget(nameEdit, row, 1);
    row++;

    form->addWidget(new QLabel("Hostname:"), row, 0);
    auto *hostEdit = new QLineEdit();
    form->addWidget(hostEdit, row, 1);
    row++;

    form->addWidget(new QLabel("Port:"), row, 0);
    auto *portEdit = new QLineEdit("22");
    form->addWidget(portEdit, row, 1);
    row++;

    form->addWidget(new QLabel("Username:"), row, 0);
    auto *userEdit = new QLineEdit();
    form->addWidget(userEdit, row, 1);
    row++;

    form->addWidget(new QLabel("Auth Method:"), row, 0);
    auto *authCombo = new QComboBox();
    authCombo->addItem("Password");
    authCombo->addItem("Public Key");
    authCombo->addItem("Both");
    form->addWidget(authCombo, row, 1);
    row++;

    form->addWidget(new QLabel("SSH Key:"), row, 0);
    auto *keyCombo = new QComboBox();
    int keyComboCount = m_controller->get_key_combo_count();
    for (int k = 0; k < keyComboCount; ++k) {
        keyCombo->addItem(m_controller->get_key_combo_label(k));
    }
    form->addWidget(keyCombo, row, 1);
    row++;

    auto *cloudflareCheck = new QCheckBox("Use Cloudflare Tunnel");
    form->addWidget(cloudflareCheck, row, 0, 1, 2);
    row++;

    // Local port forwards (ssh -L), started each time the terminal connects.
    auto *fwdGroup = new QGroupBox("Port Forwarding");
    auto *fwdLayout = new QVBoxLayout(fwdGroup);
    auto *fwdHint = new QLabel("Local forwards open a port on this computer and tunnel it "
                               "through the SSH server. They run while a terminal session is open.");
    fwdHint->setWordWrap(true);
    fwdLayout->addWidget(fwdHint);

    auto *fwdTree = new QTreeWidget();
    fwdTree->setColumnCount(3);
    fwdTree->setHeaderLabels({"Name", "Local", "Destination"});
    fwdTree->setRootIsDecorated(false);
    fwdTree->setUniformRowHeights(true);
    fwdTree->setSelectionMode(QAbstractItemView::SingleSelection);
    fwdTree->setMinimumHeight(120);
    fwdTree->header()->setSectionResizeMode(0, QHeaderView::Stretch);
    fwdTree->header()->setSectionResizeMode(1, QHeaderView::ResizeToContents);
    fwdTree->header()->setSectionResizeMode(2, QHeaderView::ResizeToContents);
    fwdLayout->addWidget(fwdTree);

    auto *fwdButtons = new QHBoxLayout();
    auto *fwdAdd = new QPushButton(QIcon::fromTheme("list-add"), "Add");
    auto *fwdEdit = new QPushButton(QIcon::fromTheme("document-edit"), "Edit");
    auto *fwdRemove = new QPushButton(QIcon::fromTheme("list-remove"), "Remove");
    fwdAdd->setToolTip("Add a local port forward");
    fwdEdit->setToolTip("Edit the selected port forward");
    fwdRemove->setToolTip("Remove the selected port forward");
    fwdButtons->addWidget(fwdAdd);
    fwdButtons->addWidget(fwdEdit);
    fwdButtons->addWidget(fwdRemove);
    fwdButtons->addStretch();
    fwdLayout->addLayout(fwdButtons);
    form->addWidget(fwdGroup, row, 0, 1, 2);
    form->setRowStretch(row, 1);
    row++;

    auto updateFwdButtons = [=]() {
        bool sel = fwdTree->currentItem() != nullptr;
        fwdEdit->setEnabled(sel);
        fwdRemove->setEnabled(sel);
    };
    updateFwdButtons();
    QObject::connect(fwdTree, &QTreeWidget::currentItemChanged, dlg, updateFwdButtons);

    // Reject a second forward on the same listen address and port.
    auto listenInUse = [=](const QJsonObject &f, QTreeWidgetItem *except) {
        for (int r = 0; r < fwdTree->topLevelItemCount(); ++r) {
            QTreeWidgetItem *other = fwdTree->topLevelItem(r);
            if (other == except) continue;
            QJsonObject o = forwardFromRow(other);
            if (o["local_port"].toInt() == f["local_port"].toInt()
                && o["local_host"].toString() == f["local_host"].toString())
                return true;
        }
        return false;
    };

    QObject::connect(fwdAdd, &QPushButton::clicked, dlg, [=]() {
        QJsonObject f;
        while (editForwardDialog(dlg, f, true)) {
            if (listenInUse(f, nullptr)) {
                QMessageBox::warning(dlg, "Port Forward",
                    "Another forward already listens on " + forwardListen(f) + ".");
                continue;
            }
            auto *item = new QTreeWidgetItem(fwdTree);
            setForwardRow(item, f);
            fwdTree->setCurrentItem(item);
            break;
        }
    });

    auto editSelected = [=]() {
        QTreeWidgetItem *item = fwdTree->currentItem();
        if (!item) return;
        QJsonObject f = forwardFromRow(item);
        while (editForwardDialog(dlg, f, false)) {
            if (listenInUse(f, item)) {
                QMessageBox::warning(dlg, "Port Forward",
                    "Another forward already listens on " + forwardListen(f) + ".");
                continue;
            }
            setForwardRow(item, f);
            break;
        }
    };
    QObject::connect(fwdEdit, &QPushButton::clicked, dlg, editSelected);
    QObject::connect(fwdTree, &QTreeWidget::itemDoubleClicked, dlg, editSelected);

    QObject::connect(fwdRemove, &QPushButton::clicked, dlg, [=]() {
        delete fwdTree->currentItem();
        updateFwdButtons();
    });

    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Save | QDialogButtonBox::Cancel);
    form->addWidget(buttons, row, 0, 1, 2);
    QObject::connect(buttons, &QDialogButtonBox::accepted, dlg, &QDialog::accept);
    QObject::connect(buttons, &QDialogButtonBox::rejected, dlg, &QDialog::reject);

    // Pre-populate for edit mode
    if (isEdit) {
        QString json = m_controller->get_connection_json(editIndex);
        QJsonDocument doc = QJsonDocument::fromJson(json.toUtf8());
        if (doc.isObject()) {
            QJsonObject obj = doc.object();
            nameEdit->setText(obj["name"].toString());
            hostEdit->setText(obj["hostname"].toString());
            portEdit->setText(QString::number(obj["port"].toInt()));
            userEdit->setText(obj["username"].toString());

            QString authStr = obj["auth_method"].toString();
            if (authStr == "Password") authCombo->setCurrentIndex(0);
            else if (authStr == "PublicKey") authCombo->setCurrentIndex(1);
            else if (authStr == "Both") authCombo->setCurrentIndex(2);

            cloudflareCheck->setChecked(obj["use_cloudflare_tunnel"].toBool());

            // Select the matching key in the combo box
            QString keyId = obj["key_pair_id"].toString();
            int keyIdx = m_controller->find_key_combo_index(keyId);
            keyCombo->setCurrentIndex(keyIdx);

            for (const auto &t : obj["tunnels"].toArray()) {
                auto *item = new QTreeWidgetItem(fwdTree);
                setForwardRow(item, t.toObject());
            }
        }
    }

    if (dlg->exec() == QDialog::Accepted) {
        QString name = nameEdit->text().trimmed();
        QString host = hostEdit->text().trimmed();
        int port = portEdit->text().toInt();
        QString user = userEdit->text().trimmed();
        int authMethod = authCombo->currentIndex();
        int keyIndex = keyCombo->currentIndex();
        bool useCloudflare = cloudflareCheck->isChecked();

        if (port <= 0 || port > 65535) port = 22;

        QJsonArray tunnels;
        for (int r = 0; r < fwdTree->topLevelItemCount(); ++r)
            tunnels.append(forwardFromRow(fwdTree->topLevelItem(r)));
        QString tunnelsJson = QString::fromUtf8(QJsonDocument(tunnels).toJson(QJsonDocument::Compact));

        QString result = m_controller->save_connection(
            name, host, port, user, useCloudflare, authMethod, keyIndex, tunnelsJson, editIndex);
        if (!result.isEmpty()) {
            QMessageBox::critical(this, "Error", result);
        } else {
            refreshConnectionList();
        }
    }
    dlg->deleteLater();
}

void MainWindow::onDeleteConnection(int index)
{
    QString name = m_controller->get_connection_name(index);
    auto reply = QMessageBox::question(this, "Delete Connection",
        "Delete connection '" + name + "'?",
        QMessageBox::Yes | QMessageBox::No);
    if (reply == QMessageBox::Yes) {
        m_controller->delete_connection(index);
        refreshConnectionList();
    }
}

void MainWindow::onKeyManager()
{
    auto *dlg = new QDialog(this);
    dlg->setWindowTitle("Key Manager");
    dlg->resize(700, 500);
    dlg->setModal(true);

    auto *mainLayout = new QVBoxLayout(dlg);

    // --- Key list ---
    auto *keyList = new QListWidget();
    keyList->setVerticalScrollMode(QAbstractItemView::ScrollPerPixel);

    auto refreshKeys = [this, keyList]() {
        keyList->clear();
        int count = m_controller->get_key_count();
        for (int i = 0; i < count; ++i) {
            QString name = m_controller->get_key_name(i);
            QString subtitle = m_controller->get_key_subtitle(i);

            auto *w = new QWidget();
            auto *lay = new QVBoxLayout(w);
            lay->setContentsMargins(4, 4, 4, 4);
            lay->setSpacing(2);

            auto *nameLabel = new QLabel(name);
            nameLabel->setStyleSheet("font-size: 14px; font-weight: bold;");
            auto *subLabel = new QLabel(subtitle);
            subLabel->setStyleSheet("font-size: 10px;");
            subLabel->setEnabled(false);
            subLabel->setWordWrap(true);

            lay->addWidget(nameLabel);
            lay->addWidget(subLabel);

            auto *item = new QListWidgetItem();
            item->setSizeHint(w->sizeHint() + QSize(0, 8));
            item->setData(Qt::UserRole, i);
            keyList->addItem(item);
            keyList->setItemWidget(item, w);
        }
    };
    refreshKeys();
    mainLayout->addWidget(keyList, 1);

    // --- Action buttons row ---
    auto *actionRow = new QHBoxLayout();

    auto *generateBtn = new QPushButton("Generate Key");
    generateBtn->setProperty("primary", true);
    auto *importBtn = new QPushButton("Import Key");
    auto *copyBtn = new QPushButton("Copy Public Key");
    auto *deleteBtn = new QPushButton("Delete Key");

    actionRow->addWidget(generateBtn);
    actionRow->addWidget(importBtn);
    actionRow->addWidget(copyBtn);
    actionRow->addWidget(deleteBtn);
    actionRow->addStretch();
    mainLayout->addLayout(actionRow);

    // --- Backup buttons row ---
    auto *backupRow = new QHBoxLayout();
    auto *exportBtn = new QPushButton("Export Encrypted Backup");
    auto *importBackupBtn = new QPushButton("Import Encrypted Backup");
    backupRow->addWidget(exportBtn);
    backupRow->addWidget(importBackupBtn);
    backupRow->addStretch();
    mainLayout->addLayout(backupRow);

    // --- Close button ---
    auto *closeBtn = new QPushButton("Close");
    mainLayout->addWidget(closeBtn, 0, Qt::AlignRight);
    QObject::connect(closeBtn, &QPushButton::clicked, dlg, &QDialog::accept);

    // === Generate Key ===
    QObject::connect(generateBtn, &QPushButton::clicked, dlg, [this, dlg, refreshKeys]() {
        auto *genDlg = new QDialog(dlg);
        genDlg->setWindowTitle("Generate SSH Key");
        genDlg->resize(400, 200);
        genDlg->setModal(true);

        auto *form = new QGridLayout(genDlg);
        form->addWidget(new QLabel("Key Name:"), 0, 0);
        auto *nameEdit = new QLineEdit();
        form->addWidget(nameEdit, 0, 1);

        form->addWidget(new QLabel("Algorithm:"), 1, 0);
        auto *algoCombo = new QComboBox();
        algoCombo->addItem("Ed25519");
        algoCombo->addItem("ECDSA NIST P-256");
        algoCombo->addItem("RSA SHA2-512");
        form->addWidget(algoCombo, 1, 1);

        form->addWidget(new QLabel("Passphrase (optional):"), 2, 0);
        auto *passEdit = new QLineEdit();
        passEdit->setEchoMode(QLineEdit::Password);
        form->addWidget(passEdit, 2, 1);

        auto *buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
        form->addWidget(buttons, 3, 0, 1, 2);
        QObject::connect(buttons, &QDialogButtonBox::accepted, genDlg, &QDialog::accept);
        QObject::connect(buttons, &QDialogButtonBox::rejected, genDlg, &QDialog::reject);

        if (genDlg->exec() == QDialog::Accepted) {
            QString name = nameEdit->text().trimmed();
            QString pass = passEdit->text();
            int algo = algoCombo->currentIndex();
            QString result = m_controller->generate_key(name, pass, algo);
            if (result.startsWith("Generated")) {
                QMessageBox::information(dlg, "Key Generated", result);
                refreshKeys();
            } else {
                QMessageBox::critical(dlg, "Error", result);
            }
        }
        genDlg->deleteLater();
    });

    // === Import Key ===
    QObject::connect(importBtn, &QPushButton::clicked, dlg, [this, dlg, refreshKeys]() {
        auto *impDlg = new QDialog(dlg);
        impDlg->setWindowTitle("Import SSH Key");
        impDlg->resize(500, 180);
        impDlg->setModal(true);

        auto *form = new QGridLayout(impDlg);
        form->addWidget(new QLabel("Key Name:"), 0, 0);
        auto *nameEdit = new QLineEdit();
        form->addWidget(nameEdit, 0, 1);

        form->addWidget(new QLabel("Private Key:"), 1, 0);
        auto *privLabel = new QLabel("No file selected");
        privLabel->setEnabled(false);
        auto *privBtn = new QPushButton("Browse...");
        auto *privRow = new QHBoxLayout();
        privRow->addWidget(privLabel, 1);
        privRow->addWidget(privBtn);
        form->addLayout(privRow, 1, 1);

        form->addWidget(new QLabel("Public Key:"), 2, 0);
        auto *pubLabel = new QLabel("No file selected");
        pubLabel->setEnabled(false);
        auto *pubBtn = new QPushButton("Browse...");
        auto *pubRow = new QHBoxLayout();
        pubRow->addWidget(pubLabel, 1);
        pubRow->addWidget(pubBtn);
        form->addLayout(pubRow, 2, 1);

        QObject::connect(privBtn, &QPushButton::clicked, impDlg, [impDlg, privLabel]() {
            QString path = QFileDialog::getOpenFileName(impDlg, "Select Private Key");
            if (!path.isEmpty()) privLabel->setText(path);
        });
        QObject::connect(pubBtn, &QPushButton::clicked, impDlg, [impDlg, pubLabel]() {
            QString path = QFileDialog::getOpenFileName(impDlg, "Select Public Key");
            if (!path.isEmpty()) pubLabel->setText(path);
        });

        auto *buttons = new QDialogButtonBox(QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
        form->addWidget(buttons, 3, 0, 1, 2);
        QObject::connect(buttons, &QDialogButtonBox::accepted, impDlg, &QDialog::accept);
        QObject::connect(buttons, &QDialogButtonBox::rejected, impDlg, &QDialog::reject);

        if (impDlg->exec() == QDialog::Accepted) {
            QString name = nameEdit->text().trimmed();
            QString privPath = privLabel->text();
            QString pubPath = pubLabel->text();
            QString result = m_controller->import_key(name, privPath, pubPath);
            if (result.startsWith("ERROR:")) {
                QMessageBox::critical(dlg, "Import Failed", result.mid(6));
            } else {
                QMessageBox::information(dlg, "Key Imported", result);
                refreshKeys();
            }
        }
        impDlg->deleteLater();
    });

    // === Copy Public Key ===
    QObject::connect(copyBtn, &QPushButton::clicked, dlg, [this, dlg, keyList]() {
        auto *current = keyList->currentItem();
        if (!current) {
            QMessageBox::warning(dlg, "No Selection", "Please select a key first.");
            return;
        }
        int index = current->data(Qt::UserRole).toInt();
        QString result = m_controller->copy_public_key(index);
        if (result.startsWith("ERROR:")) {
            QMessageBox::critical(dlg, "Error", result.mid(6));
        } else {
            QApplication::clipboard()->setText(result);
            QMessageBox::information(dlg, "Copied", "Public key copied to clipboard.");
        }
    });

    // === Delete Key ===
    QObject::connect(deleteBtn, &QPushButton::clicked, dlg, [this, dlg, keyList, refreshKeys]() {
        auto *current = keyList->currentItem();
        if (!current) {
            QMessageBox::warning(dlg, "No Selection", "Please select a key to delete.");
            return;
        }
        int index = current->data(Qt::UserRole).toInt();
        QString name = m_controller->get_key_name(index);
        auto reply = QMessageBox::question(dlg, "Delete Key",
            "Delete key '" + name + "'? This cannot be undone.",
            QMessageBox::Yes | QMessageBox::No);
        if (reply == QMessageBox::Yes) {
            m_controller->delete_key(index);
            refreshKeys();
        }
    });

    // === Export Encrypted Backup ===
    QObject::connect(exportBtn, &QPushButton::clicked, dlg, [this, dlg]() {
        bool ok = false;
        QString passphrase = QInputDialog::getText(dlg, "Backup Passphrase",
            "Enter a passphrase to encrypt the backup:", QLineEdit::Password, QString(), &ok);
        if (!ok || passphrase.isEmpty()) return;

        bool ok2 = false;
        QString confirm = QInputDialog::getText(dlg, "Confirm Passphrase",
            "Confirm the passphrase:", QLineEdit::Password, QString(), &ok2);
        if (!ok2) return;
        if (passphrase != confirm) {
            QMessageBox::critical(dlg, "Mismatch", "Passphrases do not match.");
            return;
        }

        QString path = QFileDialog::getSaveFileName(dlg, "Export Key Backup",
            "keys_backup.wkbk", "Encrypted Backup (*.wkbk);;All Files (*)");
        if (path.isEmpty()) return;

        QString result = m_controller->export_key_backup(path, passphrase);
        if (!result.isEmpty()) {
            QMessageBox::critical(dlg, "Export Failed", result);
        } else {
            QMessageBox::information(dlg, "Backup", "Key backup exported successfully.");
        }
    });

    // === Import Encrypted Backup ===
    QObject::connect(importBackupBtn, &QPushButton::clicked, dlg, [this, dlg, refreshKeys]() {
        QString path = QFileDialog::getOpenFileName(dlg, "Import Key Backup",
            QString(), "Encrypted Backup (*.wkbk);;All Files (*)");
        if (path.isEmpty()) return;

        bool ok = false;
        QString passphrase = QInputDialog::getText(dlg, "Backup Passphrase",
            "Enter the backup passphrase:", QLineEdit::Password, QString(), &ok);
        if (!ok) return;

        QString result = m_controller->import_key_backup(path, passphrase);
        if (result.startsWith("Failed") || result.startsWith("Read failed")) {
            QMessageBox::critical(dlg, "Import Failed", result);
        } else {
            QMessageBox::information(dlg, "Restore", result);
            refreshKeys();
        }
    });

    dlg->exec();
    dlg->deleteLater();
}

void MainWindow::onPreferences()
{
    // ─── Preferences Dialog ────────────────────────────────
    // Three categories in a sidebar, each a QFormLayout page in a
    // QStackedWidget. On Save, we build a single JSON payload and push
    // it through AppController::save_preferences_json, which updates
    // Settings and persists to disk. New terminal tabs will pick up the
    // new values on next open.

    QDialog dlg(this);
    dlg.setWindowTitle("Preferences");
    dlg.resize(720, 520);

    auto *mainLayout = new QVBoxLayout(&dlg);

    auto *body = new QHBoxLayout();
    mainLayout->addLayout(body, 1);

    auto *sidebar = new QListWidget();
    sidebar->setMinimumWidth(184);
    sidebar->setMaximumWidth(200);
    sidebar->addItem("Terminal");
    sidebar->addItem("Connection");
    sidebar->addItem("Interface");
    body->addWidget(sidebar);

    auto *stack = new QStackedWidget();
    body->addWidget(stack, 1);

    // ── Terminal page ──
    auto *terminalPage = new QWidget();
    auto *tForm = new QFormLayout(terminalPage);

    auto *fontCombo = new QFontComboBox();
    fontCombo->setFontFilters(QFontComboBox::MonospacedFonts);
    QString curFont = m_controller->get_setting(QString("font_family"));
    if (!curFont.isEmpty()) fontCombo->setCurrentFont(QFont(curFont));
    tForm->addRow("Font:", fontCombo);

    auto *fontSize = new QSpinBox();
    fontSize->setRange(6, 72);
    fontSize->setValue(m_controller->get_setting(QString("font_size")).toInt());
    if (fontSize->value() < 6) fontSize->setValue(13);
    tForm->addRow("Font size:", fontSize);

    auto *scrollback = new QSpinBox();
    scrollback->setRange(0, 1000000);
    scrollback->setSingleStep(1000);
    scrollback->setValue(m_controller->get_setting(QString("scrollback_lines")).toInt());
    if (scrollback->value() <= 0) scrollback->setValue(10000);
    tForm->addRow("Scrollback lines:", scrollback);

    auto *termType = new QComboBox();
    termType->addItems({"xterm-256color", "xterm", "vt100", "vt220", "linux", "screen-256color"});
    QString curTermType = m_controller->get_setting(QString("default_terminal_type"));
    int tIdx = termType->findText(curTermType);
    if (tIdx >= 0) termType->setCurrentIndex(tIdx);
    else if (!curTermType.isEmpty()) { termType->addItem(curTermType); termType->setCurrentText(curTermType); }
    termType->setEditable(true);
    tForm->addRow("Terminal type ($TERM):", termType);

    auto *colorScheme = new QComboBox();
    QStringList schemes = QTermWidget::availableColorSchemes();
    schemes.sort();
    colorScheme->addItems(schemes);
    QString curScheme = m_controller->get_setting(QString("terminal_color_scheme"));
    int sIdx = colorScheme->findText(curScheme);
    if (sIdx >= 0) colorScheme->setCurrentIndex(sIdx);
    else {
        int fallbackIdx = colorScheme->findText("BreezeModified");
        if (fallbackIdx < 0) fallbackIdx = colorScheme->findText("Linux");
        if (fallbackIdx >= 0) colorScheme->setCurrentIndex(fallbackIdx);
    }
    tForm->addRow("Color scheme:", colorScheme);

    auto *cursorShape = new QComboBox();
    cursorShape->addItem("Block", 0);
    cursorShape->addItem("Underline", 1);
    cursorShape->addItem("I-Beam", 2);
    int curCursor = m_controller->get_setting(QString("cursor_shape")).toInt();
    cursorShape->setCurrentIndex(cursorShape->findData(curCursor));
    if (cursorShape->currentIndex() < 0) cursorShape->setCurrentIndex(0);
    tForm->addRow("Cursor shape:", cursorShape);

    auto *cursorBlink = new QCheckBox("Blinking cursor");
    cursorBlink->setChecked(m_controller->get_setting(QString("cursor_blink")) == "true");
    tForm->addRow("", cursorBlink);

    stack->addWidget(terminalPage);

    // ── Connection page ──
    auto *connPage = new QWidget();
    auto *cForm = new QFormLayout(connPage);

    auto *keepalive = new QSpinBox();
    keepalive->setRange(0, 3600);
    keepalive->setSuffix(" s");
    keepalive->setSpecialValueText("Disabled");
    keepalive->setValue(m_controller->get_setting(QString("keepalive_interval_secs")).toInt());
    cForm->addRow("Keepalive interval:", keepalive);

    auto *keepaliveMax = new QSpinBox();
    keepaliveMax->setRange(1, 100);
    keepaliveMax->setValue(qMax(1, m_controller->get_setting(QString("keepalive_max")).toInt()));
    cForm->addRow("Max missed keepalives:", keepaliveMax);

    auto *connTimeout = new QSpinBox();
    connTimeout->setRange(0, 86400);
    connTimeout->setSuffix(" s");
    connTimeout->setSpecialValueText("Disabled");
    connTimeout->setValue(m_controller->get_setting(QString("connection_timeout_secs")).toInt());
    cForm->addRow("Inactivity timeout:", connTimeout);

    auto *connNote = new QLabel(
        "Settings take effect on new sessions. Existing sessions keep their\n"
        "current keepalive and timeout values.");
    connNote->setWordWrap(true);
    connNote->setEnabled(false);
    cForm->addRow("", connNote);

    stack->addWidget(connPage);

    // ── Interface page ──
    auto *ifacePage = new QWidget();
    auto *iForm = new QFormLayout(ifacePage);

    auto *appFont = new QFontComboBox();
    QString curAppFont = m_controller->get_setting(QString("app_font_family"));
    if (!curAppFont.isEmpty()) appFont->setCurrentFont(QFont(curAppFont));
    iForm->addRow("UI font:", appFont);

    auto *appFontSize = new QSpinBox();
    appFontSize->setRange(6, 48);
    appFontSize->setValue(qMax(6, m_controller->get_setting(QString("app_font_size")).toInt()));
    iForm->addRow("UI font size:", appFontSize);

    auto *connNameSize = new QSpinBox();
    connNameSize->setRange(6, 48);
    connNameSize->setValue(qMax(6, m_controller->get_setting(QString("connection_name_font_size")).toInt()));
    iForm->addRow("Connection name size:", connNameSize);

    auto *connSubSize = new QSpinBox();
    connSubSize->setRange(6, 48);
    connSubSize->setValue(qMax(6, m_controller->get_setting(QString("connection_subtitle_font_size")).toInt()));
    iForm->addRow("Connection subtitle size:", connSubSize);

    auto *ifaceNote = new QLabel(
        "Button, list, and dialog colors follow the system theme.\n"
        "Font settings affect new tabs and reopened dialogs.");
    ifaceNote->setWordWrap(true);
    ifaceNote->setEnabled(false);
    iForm->addRow("", ifaceNote);

    stack->addWidget(ifacePage);

    connect(sidebar, &QListWidget::currentRowChanged, stack, &QStackedWidget::setCurrentIndex);
    sidebar->setCurrentRow(0);

    // ── OK / Cancel ──
    auto *buttons = new QDialogButtonBox(
        QDialogButtonBox::Ok | QDialogButtonBox::Cancel);
    auto *resetButton = buttons->addButton("Restore Defaults", QDialogButtonBox::ResetRole);
    mainLayout->addWidget(buttons);

    connect(buttons, &QDialogButtonBox::rejected, &dlg, &QDialog::reject);
    connect(buttons, &QDialogButtonBox::clicked, &dlg, [&](QAbstractButton *button) {
        if (button != resetButton) return;
        auto answer = QMessageBox::question(
            &dlg, "Restore Defaults",
            "Reset all preferences to their defaults? The UI font changes immediately; session settings apply to new sessions.",
            QMessageBox::Yes | QMessageBox::No, QMessageBox::No);
        if (answer != QMessageBox::Yes) return;

        QString err = m_controller->reset_preferences();
        if (!err.isEmpty()) {
            QMessageBox::warning(&dlg, "Restore Defaults", err);
            return;
        }
        applyAppFont();
        refreshConnectionList();
        dlg.accept();
    });
    connect(buttons, &QDialogButtonBox::accepted, &dlg, [&]() {
        QJsonObject o;
        o["font_family"] = fontCombo->currentFont().family();
        o["font_size"] = fontSize->value();
        o["scrollback_lines"] = scrollback->value();
        o["default_terminal_type"] = termType->currentText();
        o["terminal_color_scheme"] = colorScheme->currentText();
        o["cursor_shape"] = cursorShape->currentData().toInt();
        o["cursor_blink"] = cursorBlink->isChecked();

        o["keepalive_interval_secs"] = keepalive->value();
        o["keepalive_max"] = keepaliveMax->value();
        o["connection_timeout_secs"] = connTimeout->value();

        o["app_font_family"] = appFont->currentFont().family();
        o["app_font_size"] = appFontSize->value();
        o["connection_name_font_size"] = connNameSize->value();
        o["connection_subtitle_font_size"] = connSubSize->value();

        QString json = QString::fromUtf8(
            QJsonDocument(o).toJson(QJsonDocument::Compact));
        QString err = m_controller->save_preferences_json(json);
        if (!err.isEmpty()) {
            QMessageBox::warning(&dlg, "Preferences", err);
            return;
        }
        applyAppFont();
        refreshConnectionList();
        dlg.accept();
    });

    dlg.exec();
}

void MainWindow::onBackupConnections()
{
    QString path = QFileDialog::getSaveFileName(this, "Backup Connections",
        "connections_backup.json", "JSON Files (*.json)");
    if (path.isEmpty()) return;

    QString result = m_controller->export_connections_backup(path);
    if (!result.isEmpty()) {
        QMessageBox::critical(this, "Backup Failed", result);
    } else {
        QMessageBox::information(this, "Backup", "Connections backed up successfully.");
    }
}

void MainWindow::onRestoreConnections()
{
    QString path = QFileDialog::getOpenFileName(this, "Restore Connections",
        QString(), "JSON Files (*.json);;All Files (*)");
    if (path.isEmpty()) return;

    QString result = m_controller->import_connections_backup(path);
    if (result.startsWith("Import failed")) {
        QMessageBox::critical(this, "Restore Failed", result);
    } else {
        QMessageBox::information(this, "Restore", result);
        refreshConnectionList();
    }
}

void MainWindow::onSearchChanged(const QString &text)
{
    Q_UNUSED(text);
    refreshConnectionList();
}

bool MainWindow::eventFilter(QObject *obj, QEvent *event)
{
    if (event->type() == QEvent::ToolTip) {
        auto *w = qobject_cast<QWidget*>(obj);
        if (w && w->property("tipAbove").toBool()) {
            // Place the tooltip centred just above the button rather than
            // below the cursor. QToolTip adds its own offset below the point
            // it is given, so aim high enough to land above the button.
            QString tip = w->toolTip();
            QFontMetrics fm(QToolTip::font());
            QSize tipSize = fm.size(Qt::TextSingleLine, tip) + QSize(12, 8);
            QPoint top = w->mapToGlobal(QPoint(w->width() / 2, 0));
            QPoint pos(top.x() - tipSize.width() / 2 - 2,
                       top.y() - tipSize.height() - 4 - 16);
            QToolTip::showText(pos, tip, w);
            return true;
        }
    }
    if (event->type() == QEvent::Resize) {
        auto *term = qobject_cast<QTermWidget*>(obj);
        if (term) {
            // Find the session ID for this terminal widget
            for (auto it = m_tabSessions.begin(); it != m_tabSessions.end(); ++it) {
                if (m_tabWidget->widget(it.key()) == term) {
                    int cols = term->screenColumnsCount();
                    int rows = term->screenLinesCount();
                    if (cols > 0 && rows > 0) {
                        m_controller->resize_session(it.value(), cols, rows);
                    }
                    break;
                }
            }
        }
    }
    return QMainWindow::eventFilter(obj, event);
}

void MainWindow::addTerminalTab(const QString &sessionId, const QString &title)
{
    auto *term = new QTermWidget(0, this);

    // Pull user-configured appearance from settings. These are applied per
    // new tab — existing tabs keep their current styling until reopened.
    QString colorScheme = m_controller->get_setting(QString("terminal_color_scheme"));
    QStringList availableSchemes = QTermWidget::availableColorSchemes();
    if (colorScheme == "Breeze") colorScheme = "BreezeModified";
    if (!availableSchemes.contains(colorScheme)) {
        if (availableSchemes.contains("BreezeModified")) {
            colorScheme = "BreezeModified";
        } else if (availableSchemes.contains("Linux")) {
            colorScheme = "Linux";
        } else if (!availableSchemes.isEmpty()) {
            colorScheme = availableSchemes.first();
        }
    }
    term->setColorScheme(colorScheme);
    term->setScrollBarPosition(QTermWidgetInterface::ScrollBarRight);

    QString scrollbackStr = m_controller->get_setting(QString("scrollback_lines"));
    int scrollback = scrollbackStr.isEmpty() ? 10000 : scrollbackStr.toInt();
    term->setHistorySize(scrollback);

    // Cursor options. QTermWidget's KeyboardCursorShape:
    //   0=Block, 1=Underline, 2=IBeam
    // (QTermWidget does not expose a public bell-mode API, so the bell
    // setting is persisted but not yet applied.)
    QString cursorShapeStr = m_controller->get_setting(QString("cursor_shape"));
    int cursorShape = cursorShapeStr.isEmpty() ? 0 : cursorShapeStr.toInt();
    term->setKeyboardCursorShape((QTermWidget::KeyboardCursorShape)cursorShape);

    QString blinkStr = m_controller->get_setting(QString("cursor_blink"));
    bool blink = (blinkStr == "true");
    term->setBlinkingCursor(blink);

    QString fontFamily = m_controller->get_setting(QString("font_family"));
    if (fontFamily.isEmpty()) fontFamily = "Monospace";
    QString fontSizeStr = m_controller->get_setting(QString("font_size"));
    int fontSize = fontSizeStr.isEmpty() ? 13 : fontSizeStr.toInt();
    QFont font(fontFamily, fontSize);
    font.setStyleHint(QFont::Monospace);
    term->setTerminalFont(font);

    term->startTerminalTeletype();
    // Reapply the scheme after the terminal display and emulator are active.
    // This keeps the first frame consistent with QTermWidget's own palette.
    term->setColorScheme(colorScheme);

    // Get the PTY slave fd and set raw mode to disable line discipline
    // processing (echo, canonical mode, signal chars, output post-processing).
    // The SSH server already handles all terminal processing.
    int slaveFd = term->getPtySlaveFd();
    int flags = slaveFd >= 0 ? fcntl(slaveFd, F_GETFL) : -1;
    if (flags < 0 || fcntl(slaveFd, F_SETFL, flags | O_NONBLOCK) < 0) {
        m_controller->disconnect_session(sessionId);
        term->deleteLater();
        QMessageBox::warning(this, "Terminal Error", "Could not open the local terminal for output.");
        return;
    }
    {
        struct termios raw;
        if (tcgetattr(slaveFd, &raw) == 0) {
            cfmakeraw(&raw);
            tcsetattr(slaveFd, TCSANOW, &raw);
        }
        m_sessionSlaveFds[sessionId] = slaveFd;
    }

    // When user types, QTermWidget emits sendData — forward to SSH session
    connect(term, &QTermWidget::sendData, this,
        [this, sessionId](const char *data, int len) {
            QString str = QString::fromUtf8(data, len);
            m_controller->send_ssh_data(sessionId, str);
        });

    // Clipboard: right-click context menu plus Ctrl+Shift+C / Ctrl+Shift+V
    // (and Shift+Insert) shortcuts. Plain Ctrl+C / Ctrl+V must keep going to
    // the remote shell. Middle-click pastes the X primary selection natively.
    term->setContextMenuPolicy(Qt::CustomContextMenu);
    connect(term, &QWidget::customContextMenuRequested, this, [term](const QPoint &pos) {
        QMenu menu(term);
        auto *copyAct = menu.addAction(QIcon::fromTheme("edit-copy"), "Copy");
        copyAct->setShortcut(QKeySequence("Ctrl+Shift+C"));
        copyAct->setEnabled(!term->selectedText(true).isEmpty());
        auto *pasteAct = menu.addAction(QIcon::fromTheme("edit-paste"), "Paste");
        pasteAct->setShortcut(QKeySequence("Ctrl+Shift+V"));
        pasteAct->setEnabled(!QApplication::clipboard()->text().isEmpty());
        menu.addSeparator();
        auto *clearAct = menu.addAction(QIcon::fromTheme("edit-clear"), "Clear Scrollback");

        // Link actions (open URL, copy link address) for whatever is under the cursor
        QList<QAction*> filterActs = term->filterActions(pos);
        if (!filterActs.isEmpty()) {
            menu.addSeparator();
            menu.addActions(filterActs);
        }

        QAction *chosen = menu.exec(term->mapToGlobal(pos));
        if (chosen == copyAct) term->copyClipboard();
        else if (chosen == pasteAct) term->pasteClipboard();
        else if (chosen == clearAct) term->clear();
    });

    auto *copyShortcut = new QShortcut(QKeySequence("Ctrl+Shift+C"), term);
    copyShortcut->setContext(Qt::WidgetWithChildrenShortcut);
    connect(copyShortcut, &QShortcut::activated, term, &QTermWidget::copyClipboard);
    auto *pasteShortcut = new QShortcut(QKeySequence("Ctrl+Shift+V"), term);
    pasteShortcut->setContext(Qt::WidgetWithChildrenShortcut);
    connect(pasteShortcut, &QShortcut::activated, term, &QTermWidget::pasteClipboard);
    auto *shiftInsShortcut = new QShortcut(QKeySequence("Shift+Insert"), term);
    shiftInsShortcut->setContext(Qt::WidgetWithChildrenShortcut);
    connect(shiftInsShortcut, &QShortcut::activated, term, &QTermWidget::pasteClipboard);

    // Track terminal size changes via event filter and forward to SSH server
    term->installEventFilter(this);

    int tabIndex = m_tabWidget->addTab(term, title);
    m_tabWidget->setCurrentIndex(tabIndex);

    m_tabSessions[tabIndex] = sessionId;
    m_sessionTabs[sessionId] = tabIndex;

    // Send initial resize so the SSH server knows our actual terminal size
    // (the session was started with a default 80x24)
    int cols = term->screenColumnsCount();
    int rows = term->screenLinesCount();
    if (cols > 0 && rows > 0) {
        m_controller->resize_session(sessionId, cols, rows);
    }
}

void MainWindow::addSftpTab(const QString &sessionId, const QString &title)
{
    auto *sftp = new SftpTab(m_controller, sessionId, this);

    int tabIndex = m_tabWidget->addTab(sftp, title);
    m_tabWidget->setCurrentIndex(tabIndex);

    m_tabSessions[tabIndex] = sessionId;
    m_sessionTabs[sessionId] = tabIndex;
    m_sftpTabs[sessionId] = sftp;
}

void MainWindow::onTabCloseRequested(int tabIndex)
{
    if (m_tabSessions.contains(tabIndex)) {
        SftpTab *sftp = m_sftpTabs.value(m_tabSessions[tabIndex], nullptr);
        if (sftp && sftp->hasActiveTransfers()) {
            auto reply = QMessageBox::question(this, "Transfers in progress",
                "File transfers are still running in this tab.\n\n"
                "Close it and cancel them?",
                QMessageBox::Yes | QMessageBox::No, QMessageBox::No);
            if (reply != QMessageBox::Yes) return;
        }
    }
    if (m_tabSessions.contains(tabIndex)) {
        QString sessionId = m_tabSessions[tabIndex];
        m_controller->disconnect_session(sessionId);
        m_sessionSlaveFds.remove(sessionId);
        m_pendingOutput.remove(sessionId);
        m_sftpTabs.remove(sessionId);
        m_tabSessions.remove(tabIndex);
        m_sessionTabs.remove(sessionId);
    }
    m_tabWidget->removeTab(tabIndex);

    QMap<int, QString> newTabSessions;
    for (auto it = m_tabSessions.begin(); it != m_tabSessions.end(); ++it) {
        int idx = it.key();
        if (idx > tabIndex) idx--;
        newTabSessions[idx] = it.value();
        m_sessionTabs[it.value()] = idx;
    }
    m_tabSessions = newTabSessions;
}

void MainWindow::onPollEvents()
{
    // Let Qt drain the PTY between writes. Until all bytes reach the
    // display, leave further events for this session in its bounded queue.
    for (const QString &session : m_pendingOutput.keys()) {
        auto &bytes = m_pendingOutput[session];
        ssize_t n = ::write(m_sessionSlaveFds.value(session), bytes.constData(), bytes.size());
        if (n > 0) bytes.remove(0, n);
        else if (n < 0 && errno != EAGAIN && errno != EWOULDBLOCK && errno != EINTR) {
            m_pendingOutput.remove(session);
            m_sessionSlaveFds.remove(session);
            m_controller->disconnect_session(session);
            m_tabWidget->setTabText(m_sessionTabs.value(session), "Terminal output failed");
            continue;
        }
        if (bytes.isEmpty()) m_pendingOutput.remove(session);
    }

    QString eventsJson = m_controller->poll_events(QStringList(m_pendingOutput.keys()).join(','));
    if (eventsJson.isEmpty()) return;

    QByteArray jsonBytes = eventsJson.toUtf8();
    QJsonDocument doc = QJsonDocument::fromJson(jsonBytes);
    if (!doc.isArray()) return;

    QJsonArray events = doc.array();
    for (const auto &eventVal : events) {
        QJsonObject event = eventVal.toObject();
        QString session = event["session"].toString();
        QString type = event["type"].toString();

        if (type == "data" && m_sessionSlaveFds.contains(session)) {
            QByteArray b64 = event["data"].toString().toUtf8();
            QByteArray decoded = QByteArray::fromBase64(b64);
            m_pendingOutput[session].append(decoded);
        } else if (type == "connected") {
            // Session connected successfully
        } else if (type == "disconnected") {
            if (m_sessionTabs.contains(session)) {
                int tabIdx = m_sessionTabs[session];
                m_tabWidget->setTabText(tabIdx,
                    m_tabWidget->tabText(tabIdx) + " [disconnected]");
            }
        } else if (type == "error") {
            QString msg = event["message"].toString();
            QMessageBox::warning(this, "SSH Error", msg);
        } else if (type == "tunnel_established") {
            statusBar()->showMessage(QString("Port forward '%1' active: %2 \u2192 %3")
                .arg(event["name"].toString(), event["listen"].toString(),
                     event["target"].toString()), 10000);
        } else if (type == "tunnel_failed") {
            QMessageBox::warning(this, "Port Forward Failed",
                QString("Port forward '%1' could not listen on %2:\n%3")
                    .arg(event["name"].toString(), event["listen"].toString(),
                         event["error"].toString()));
        } else if (type.startsWith("sftp_")) {
            // Route SFTP events to the matching SftpTab
            SftpTab *tab = m_sftpTabs.value(session, nullptr);
            if (tab) {
                // strip the "sftp_" prefix before dispatching
                tab->handleSftpEvent(type.mid(5), event);
            }
        } else if (type == "host_key_verify") {
            QString hostname = event["hostname"].toString();
            QString keyType = event["key_type"].toString();
            QString fingerprint = event["fingerprint"].toString();
            QString status = event["status"].toString();

            QString msg;
            if (status == "new") {
                msg = QString("The authenticity of host '%1' can't be established.\n"
                              "%2 key fingerprint is:\n%3\n\n"
                              "Are you sure you want to continue connecting?")
                      .arg(hostname, keyType, fingerprint);
            } else {
                msg = QString("WARNING: REMOTE HOST IDENTIFICATION HAS CHANGED!\n\n"
                              "Host: %1\n%2 key fingerprint: %3\n\n"
                              "Someone could be eavesdropping on you right now!\n"
                              "Accept the new key?")
                      .arg(hostname, keyType, fingerprint);
            }

            auto reply = QMessageBox::question(this, "Host Key Verification", msg,
                QMessageBox::Yes | QMessageBox::No);
            m_controller->respond_host_key(session, reply == QMessageBox::Yes);
        }
    }


}

// Entry point called from Rust main()
extern "C" int krustyssh_run_qt(int argc, char **argv)
{
    QApplication app(argc, argv);
    app.setApplicationName("krustyssh");
    app.setApplicationVersion("4.7.0");
    app.setDesktopFileName("krustyssh");

    // Application icon — try the XDG icon theme first (populated when the
    // package is installed), then fall back to well-known install paths so
    // uninstalled dev builds still show the correct icon.
    QIcon appIcon = QIcon::fromTheme(QStringLiteral("krustyssh"));
    if (appIcon.isNull()) {
        const QString candidates[] = {
            QStringLiteral("/usr/share/pixmaps/krustyssh.png"),
            QStringLiteral("/usr/share/icons/hicolor/512x512/apps/krustyssh.png"),
            QStringLiteral("icon.png"),
        };
        for (const QString &path : candidates) {
            if (QFile::exists(path)) {
                appIcon = QIcon(path);
                break;
            }
        }
    }
    if (!appIcon.isNull()) {
        app.setWindowIcon(appIcon);
    }

    MainWindow window;
    if (!appIcon.isNull()) {
        window.setWindowIcon(appIcon);
    }
    window.show();

    return app.exec();
}
"#;

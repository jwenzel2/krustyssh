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

class QTermWidget;

#include "src/ui/bridge.cxxqt.h"

// ─── SFTP Tab Widget ──────────────────────────────────────
// Dual-pane file browser: left = local filesystem, right = remote SSH.
// All remote ops go through AppController::send_sftp_command (JSON).
// Event updates (dir listings, transfer progress) are pushed in from
// MainWindow::onPollEvents via handleSftpEvent().
class SftpTab : public QWidget {
public:
    SftpTab(AppController *controller, const QString &sessionId, QWidget *parent = nullptr);

    // Called from MainWindow::onPollEvents when an sftp_* event arrives
    // for this session. `type` is the event type minus the "sftp_" prefix.
    void handleSftpEvent(const QString &type, const QJsonObject &event);

private:
    // UI build helpers
    QWidget *buildPane(bool isLocal);
    void rebuildLocalList();
    void populateRemoteList(const QString &path, const QJsonArray &entries);
    void updateButtons();
    void setStatus(const QString &msg);
    void setTransfer(const QString &msg);

    // Actions
    void navLocalUp();
    void navLocalHome();
    void navLocalRefresh();
    void navLocalTo(const QString &path);
    void navRemoteUp();
    void navRemoteHome();
    void navRemoteRefresh();
    void navRemoteTo(const QString &path);
    void activateLocal(QTreeWidgetItem *item);
    void activateRemote(QTreeWidgetItem *item);
    void doUpload();
    void doDownload();
    void doDeleteLocal();
    void doDeleteRemote();
    void doNewFolderLocal();
    void doNewFolderRemote();
    void doRenameLocal();
    void doRenameRemote();

    // Helpers
    void sendCmd(const QJsonObject &obj);
    static QStringList selectedNames(QTreeWidget *tree);
    static QString remoteJoin(const QString &base, const QString &name);
    static QString remoteParent(const QString &path);
    static QString formatSize(qint64 bytes);
    static bool removeLocalRecursive(const QString &path);

    AppController *m_controller;
    QString m_sessionId;
    bool m_connected;

    QString m_localPath;
    QString m_remotePath;

    QTreeWidget *m_localTree;
    QTreeWidget *m_remoteTree;
    QLineEdit *m_localPathEdit;
    QLineEdit *m_remotePathEdit;
    QLabel *m_localCount;
    QLabel *m_remoteCount;
    QLabel *m_statusLabel;
    QLabel *m_transferLabel;
    QPushButton *m_uploadBtn;
    QPushButton *m_downloadBtn;
    QPushButton *m_deleteLocalBtn;
    QPushButton *m_deleteRemoteBtn;
    QPushButton *m_renameLocalBtn;
    QPushButton *m_renameRemoteBtn;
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

// No app-wide stylesheet — the app inherits the system Qt theme
// (Breeze/Fusion/etc.) in full so buttons, inputs, tabs, scrollbars
// and checkboxes render natively and follow light/dark preference.
// (Any QSS rule on a widget class — even layout-only — makes Qt fall
// back to a non-native render for that class, so we avoid them.)
static const char *APP_STYLESHEET = "";

// ─────────────────────────── SftpTab ───────────────────────────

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

static void prepareContextSelection(QTreeWidget *tree, const QPoint &pos)
{
    if (!tree) return;
    auto *item = tree->itemAt(pos);
    if (!item) return;
    if (!item->isSelected()) {
        tree->clearSelection();
        item->setSelected(true);
        tree->setCurrentItem(item);
    }
}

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

bool SftpTab::removeLocalRecursive(const QString &path)
{
    QFileInfo info(path);
    if (!info.exists()) return true;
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
    , m_localPath(QDir::homePath())
    , m_remotePath(".")
    , m_localTree(nullptr)
    , m_remoteTree(nullptr)
    , m_localPathEdit(nullptr)
    , m_remotePathEdit(nullptr)
    , m_localCount(nullptr)
    , m_remoteCount(nullptr)
    , m_statusLabel(nullptr)
    , m_transferLabel(nullptr)
    , m_uploadBtn(nullptr)
    , m_downloadBtn(nullptr)
    , m_deleteLocalBtn(nullptr)
    , m_deleteRemoteBtn(nullptr)
    , m_renameLocalBtn(nullptr)
    , m_renameRemoteBtn(nullptr)
{
    auto *outer = new QVBoxLayout(this);
    outer->setContentsMargins(8, 8, 8, 8);
    outer->setSpacing(6);

    // ── Top toolbar: status + transfer indicator + transfer action buttons
    auto *top = new QHBoxLayout();
    top->setSpacing(8);

    auto *titleLbl = new QLabel("<b>File Transfers</b>");
    m_statusLabel = new QLabel("Connecting...");
    m_statusLabel->setEnabled(false);
    m_transferLabel = new QLabel("Ready for transfers");
    m_transferLabel->setEnabled(false);

    m_uploadBtn = new QPushButton("Upload \u25B6");
    m_downloadBtn = new QPushButton("\u25C0 Download");
    m_deleteLocalBtn = new QPushButton("Delete Local");
    m_deleteRemoteBtn = new QPushButton("Delete Remote");

    auto *titleBox = new QVBoxLayout();
    titleBox->setSpacing(0);
    titleBox->addWidget(titleLbl);
    titleBox->addWidget(m_statusLabel);

    top->addLayout(titleBox);
    top->addSpacing(16);
    top->addWidget(m_transferLabel, 1);
    top->addWidget(m_uploadBtn);
    top->addWidget(m_downloadBtn);
    top->addWidget(m_deleteLocalBtn);
    top->addWidget(m_deleteRemoteBtn);
    outer->addLayout(top);

    // ── Dual panes
    auto *splitter = new QSplitter(Qt::Horizontal, this);
    splitter->addWidget(buildPane(true));
    splitter->addWidget(buildPane(false));
    splitter->setStretchFactor(0, 1);
    splitter->setStretchFactor(1, 1);
    outer->addWidget(splitter, 1);

    // ── Wire toolbar buttons
    connect(m_uploadBtn, &QPushButton::clicked, this, [this]() { doUpload(); });
    connect(m_downloadBtn, &QPushButton::clicked, this, [this]() { doDownload(); });
    connect(m_deleteLocalBtn, &QPushButton::clicked, this, [this]() { doDeleteLocal(); });
    connect(m_deleteRemoteBtn, &QPushButton::clicked, this, [this]() { doDeleteRemote(); });

    rebuildLocalList();
    updateButtons();
}

QWidget *SftpTab::buildPane(bool isLocal)
{
    auto *w = new QWidget();
    auto *l = new QVBoxLayout(w);
    l->setContentsMargins(4, 4, 4, 4);
    l->setSpacing(4);

    auto *titleLbl = new QLabel(isLocal ? "<b>Local</b>" : "<b>Remote</b>");
    auto *countLbl = new QLabel("0 items");
    countLbl->setEnabled(false);

    auto *upBtn = new QPushButton("\u2191");
    auto *homeBtn = new QPushButton("\u2302");
    auto *refreshBtn = new QPushButton("\u21BB");
    upBtn->setToolTip("Parent directory");
    homeBtn->setToolTip("Home");
    refreshBtn->setToolTip("Refresh");
    for (auto *b : {upBtn, homeBtn, refreshBtn}) {
        b->setMinimumWidth(0);
        b->setFixedWidth(32);
    }

    auto *header = new QHBoxLayout();
    header->addWidget(titleLbl);
    header->addSpacing(8);
    header->addWidget(countLbl);
    header->addStretch();
    header->addWidget(upBtn);
    header->addWidget(homeBtn);
    header->addWidget(refreshBtn);
    l->addLayout(header);

    auto *pathEdit = new QLineEdit();
    pathEdit->setPlaceholderText(isLocal ? "/home/user" : "/home/user");
    l->addWidget(pathEdit);

    auto *actionRow = new QHBoxLayout();
    auto *newFolderBtn = new QPushButton("New Folder");
    auto *renameBtn = new QPushButton("Rename");
    actionRow->addWidget(newFolderBtn);
    actionRow->addWidget(renameBtn);
    actionRow->addStretch();
    l->addLayout(actionRow);

    auto *tree = new QTreeWidget();
    tree->setColumnCount(2);
    tree->setHeaderLabels({"Name", "Size"});
    tree->setRootIsDecorated(false);
    tree->setAllColumnsShowFocus(true);
    tree->setUniformRowHeights(true);
    tree->setSelectionMode(QAbstractItemView::ExtendedSelection);
    tree->setContextMenuPolicy(Qt::CustomContextMenu);
    tree->header()->setStretchLastSection(false);
    tree->header()->setSectionResizeMode(0, QHeaderView::Stretch);
    tree->header()->setSectionResizeMode(1, QHeaderView::ResizeToContents);
    l->addWidget(tree, 1);

    if (isLocal) {
        m_localTree = tree;
        m_localPathEdit = pathEdit;
        m_localCount = countLbl;
        m_renameLocalBtn = renameBtn;
        pathEdit->setText(m_localPath);
        connect(upBtn, &QPushButton::clicked, this, [this]() { navLocalUp(); });
        connect(homeBtn, &QPushButton::clicked, this, [this]() { navLocalHome(); });
        connect(refreshBtn, &QPushButton::clicked, this, [this]() { navLocalRefresh(); });
        connect(pathEdit, &QLineEdit::returnPressed, this,
            [this, pathEdit]() { navLocalTo(pathEdit->text()); });
        connect(newFolderBtn, &QPushButton::clicked, this, [this]() { doNewFolderLocal(); });
        connect(renameBtn, &QPushButton::clicked, this, [this]() { doRenameLocal(); });
        connect(tree, &QTreeWidget::itemActivated, this,
            [this](QTreeWidgetItem *item, int) { activateLocal(item); });
        connect(tree, &QTreeWidget::itemSelectionChanged, this, [this]() { updateButtons(); });
        connect(tree, &QWidget::customContextMenuRequested, this,
            [this, tree](const QPoint &pos) {
                prepareContextSelection(tree, pos);
                auto sel = tree->selectedItems();
                if (sel.isEmpty()) return;

                QMenu menu(this);
                auto *uploadAction = menu.addAction("Upload");
                auto *renameAction = menu.addAction("Rename");
                auto *deleteAction = menu.addAction("Delete");

                renameAction->setEnabled(sel.size() == 1);

                QAction *chosen = menu.exec(tree->viewport()->mapToGlobal(pos));
                if (chosen == uploadAction) {
                    doUpload();
                } else if (chosen == renameAction) {
                    doRenameLocal();
                } else if (chosen == deleteAction) {
                    doDeleteLocal();
                }
            });
    } else {
        m_remoteTree = tree;
        m_remotePathEdit = pathEdit;
        m_remoteCount = countLbl;
        m_renameRemoteBtn = renameBtn;
        pathEdit->setText(m_remotePath);
        connect(upBtn, &QPushButton::clicked, this, [this]() { navRemoteUp(); });
        connect(homeBtn, &QPushButton::clicked, this, [this]() { navRemoteHome(); });
        connect(refreshBtn, &QPushButton::clicked, this, [this]() { navRemoteRefresh(); });
        connect(pathEdit, &QLineEdit::returnPressed, this,
            [this, pathEdit]() { navRemoteTo(pathEdit->text()); });
        connect(newFolderBtn, &QPushButton::clicked, this, [this]() { doNewFolderRemote(); });
        connect(renameBtn, &QPushButton::clicked, this, [this]() { doRenameRemote(); });
        connect(tree, &QTreeWidget::itemActivated, this,
            [this](QTreeWidgetItem *item, int) { activateRemote(item); });
        connect(tree, &QTreeWidget::itemSelectionChanged, this, [this]() { updateButtons(); });
        connect(tree, &QWidget::customContextMenuRequested, this,
            [this, tree](const QPoint &pos) {
                prepareContextSelection(tree, pos);
                auto sel = tree->selectedItems();
                if (sel.isEmpty()) return;

                QMenu menu(this);
                auto *downloadAction = menu.addAction("Download");
                auto *renameAction = menu.addAction("Rename");
                auto *deleteAction = menu.addAction("Delete");

                downloadAction->setEnabled(m_connected);
                renameAction->setEnabled(m_connected && sel.size() == 1);
                deleteAction->setEnabled(m_connected);

                QAction *chosen = menu.exec(tree->viewport()->mapToGlobal(pos));
                if (chosen == downloadAction) {
                    doDownload();
                } else if (chosen == renameAction) {
                    doRenameRemote();
                } else if (chosen == deleteAction) {
                    doDeleteRemote();
                }
            });
    }

    return w;
}

void SftpTab::rebuildLocalList()
{
    m_localTree->clear();
    QDir dir(m_localPath);
    if (!dir.exists()) {
        m_localCount->setText("(not found)");
        return;
    }
    QFileInfoList entries = dir.entryInfoList(
        QDir::AllEntries | QDir::NoDotAndDotDot | QDir::Hidden,
        QDir::DirsFirst | QDir::Name | QDir::IgnoreCase);

    for (const QFileInfo &fi : entries) {
        auto *item = new QTreeWidgetItem();
        item->setText(0, (fi.isDir() ? QString("\U0001F4C1 ") : QString("\U0001F4C4 ")) + fi.fileName());
        item->setText(1, fi.isDir() ? QString("--") : humanSize(fi.size()));
        item->setData(0, Qt::UserRole, fi.fileName());
        item->setData(0, Qt::UserRole + 1, fi.isDir());
        m_localTree->addTopLevelItem(item);
    }
    m_localCount->setText(QString::number(entries.size()) + " items");
    m_localPathEdit->setText(m_localPath);
    updateButtons();
}

void SftpTab::populateRemoteList(const QString &path, const QJsonArray &entries)
{
    m_remotePath = path;
    m_remoteTree->clear();

    // Sort: dirs first, then files, each alphabetically (case-insensitive)
    QList<QJsonObject> dirs, files;
    for (const auto &v : entries) {
        QJsonObject o = v.toObject();
        if (o["is_dir"].toBool()) dirs << o; else files << o;
    }
    auto cmp = [](const QJsonObject &a, const QJsonObject &b) {
        return a["name"].toString().toLower() < b["name"].toString().toLower();
    };
    std::sort(dirs.begin(), dirs.end(), cmp);
    std::sort(files.begin(), files.end(), cmp);

    int count = 0;
    auto addRow = [&](const QJsonObject &o) {
        bool isDir = o["is_dir"].toBool();
        QString name = o["name"].toString();
        qint64 size = (qint64)o["size"].toDouble();
        auto *item = new QTreeWidgetItem();
        item->setText(0, (isDir ? QString("\U0001F4C1 ") : QString("\U0001F4C4 ")) + name);
        item->setText(1, isDir ? QString("--") : humanSize(size));
        item->setData(0, Qt::UserRole, name);
        item->setData(0, Qt::UserRole + 1, isDir);
        m_remoteTree->addTopLevelItem(item);
        count++;
    };
    for (const auto &o : dirs) addRow(o);
    for (const auto &o : files) addRow(o);

    m_remoteCount->setText(QString::number(count) + " items");
    m_remotePathEdit->setText(m_remotePath);
    updateButtons();
}

QStringList SftpTab::selectedNames(QTreeWidget *tree)
{
    QStringList names;
    if (!tree) return names;

    auto items = tree->selectedItems();
    std::sort(items.begin(), items.end(), [tree](QTreeWidgetItem *a, QTreeWidgetItem *b) {
        return tree->indexOfTopLevelItem(a) < tree->indexOfTopLevelItem(b);
    });

    for (auto *item : items) {
        if (!item) continue;
        names << item->data(0, Qt::UserRole).toString();
    }
    return names;
}

void SftpTab::updateButtons()
{
    int localCount = m_localTree ? m_localTree->selectedItems().size() : 0;
    int remoteCount = m_remoteTree ? m_remoteTree->selectedItems().size() : 0;
    bool localSel = localCount > 0;
    bool remoteSel = remoteCount > 0;
    m_uploadBtn->setEnabled(m_connected && localSel);
    m_downloadBtn->setEnabled(m_connected && remoteSel);
    m_deleteLocalBtn->setEnabled(localSel);
    m_deleteRemoteBtn->setEnabled(m_connected && remoteSel);
    if (m_renameLocalBtn) m_renameLocalBtn->setEnabled(localCount == 1);
    if (m_renameRemoteBtn) m_renameRemoteBtn->setEnabled(m_connected && remoteCount == 1);
}

void SftpTab::setStatus(const QString &msg)
{
    if (m_statusLabel) m_statusLabel->setText(msg);
}

void SftpTab::setTransfer(const QString &msg)
{
    if (m_transferLabel) m_transferLabel->setText(msg);
}

void SftpTab::sendCmd(const QJsonObject &obj)
{
    QString json = QString::fromUtf8(QJsonDocument(obj).toJson(QJsonDocument::Compact));
    m_controller->send_sftp_command(m_sessionId, json);
}

void SftpTab::handleSftpEvent(const QString &type, const QJsonObject &event)
{
    if (type == "connected") {
        m_connected = true;
        setStatus("Connected");
        // Kick off initial remote listing
        navRemoteHome();
    } else if (type == "dir_listing") {
        QString path = event["path"].toString();
        QJsonArray entries = event["entries"].toArray();
        populateRemoteList(path, entries);
        setStatus("Connected — " + path);
    } else if (type == "progress") {
        qint64 bytes = (qint64)event["bytes"].toDouble();
        qint64 total = (qint64)event["total"].toDouble();
        if (total > 0) {
            int pct = (int)((bytes * 100) / total);
            setTransfer(QString("Transferring: %1 / %2 (%3%)")
                .arg(humanSize(bytes), humanSize(total)).arg(pct));
        } else {
            setTransfer("Transferring: " + humanSize(bytes));
        }
    } else if (type == "complete") {
        QString name = event["name"].toString();
        setTransfer("Completed: " + name);
        // Refresh both sides so the transfer result is visible
        rebuildLocalList();
        navRemoteRefresh();
    } else if (type == "error") {
        QString msg = event["message"].toString();
        setTransfer("Error: " + msg);
        QMessageBox::warning(this, "SFTP Error", msg);
    } else if (type == "conflict") {
        QString path = event["path"].toString();
        QString direction = event["direction"].toString();
        bool isDir = event["is_dir"].toBool();
        bool isUpload = (direction == "upload");

        QString title = isUpload ? "Upload Conflict" : "Download Conflict";
        QString kind = isDir ? "Directory" : "File";
        QString body = QString("%1 already exists at:\n\n%2\n\n"
                               "How do you want to proceed?")
                       .arg(kind, path);

        QDialog dlg(this);
        dlg.setWindowTitle(title);
        auto *layout = new QVBoxLayout(&dlg);
        auto *label = new QLabel(body, &dlg);
        label->setWordWrap(true);
        layout->addWidget(label);

        auto *applyAll = new QCheckBox("Apply to all remaining conflicts", &dlg);
        layout->addWidget(applyAll);

        auto *btnRow = new QHBoxLayout();
        auto *keepBtn = new QPushButton(isUpload ? "Keep Remote" : "Keep Local", &dlg);
        auto *replaceBtn = new QPushButton(
            isUpload ? "Replace Remote" : "Replace Local", &dlg);
        auto *cancelBtn = new QPushButton("Cancel Transfer", &dlg);
        replaceBtn->setDefault(true);
        btnRow->addStretch();
        btnRow->addWidget(cancelBtn);
        btnRow->addWidget(keepBtn);
        btnRow->addWidget(replaceBtn);
        layout->addLayout(btnRow);

        // Using custom result codes: 1 = keep, 2 = replace, 0 = cancel
        connect(keepBtn, &QPushButton::clicked, &dlg, [&]() { dlg.done(1); });
        connect(replaceBtn, &QPushButton::clicked, &dlg, [&]() { dlg.done(2); });
        connect(cancelBtn, &QPushButton::clicked, &dlg, [&]() { dlg.done(0); });

        int result = dlg.exec();
        bool replace = (result == 2);
        // If the user cancels, we still need to unblock the backend — tell it
        // to "keep existing" so the task doesn't hang. We could additionally
        // send a disconnect, but keeping the current file is a safer default.
        bool apply = applyAll->isChecked() || (result == 0);
        m_controller->respond_sftp_conflict(m_sessionId, replace, apply);
    } else if (type == "disconnected") {
        m_connected = false;
        setStatus("Disconnected");
        updateButtons();
    }
}

// ── Navigation ──
void SftpTab::navLocalUp()
{
    QDir d(m_localPath);
    if (d.cdUp()) {
        m_localPath = d.absolutePath();
        rebuildLocalList();
    }
}

void SftpTab::navLocalHome()
{
    m_localPath = QDir::homePath();
    rebuildLocalList();
}

void SftpTab::navLocalRefresh() { rebuildLocalList(); }

void SftpTab::navLocalTo(const QString &path)
{
    QDir d(path);
    if (!d.exists()) {
        QMessageBox::warning(this, "Local", "Path does not exist: " + path);
        m_localPathEdit->setText(m_localPath);
        return;
    }
    m_localPath = d.absolutePath();
    rebuildLocalList();
}

void SftpTab::navRemoteUp()
{
    if (!m_connected) return;
    QString p = remoteParent(m_remotePath);
    QJsonObject o;
    o["type"] = "list_dir";
    o["path"] = p;
    sendCmd(o);
}

void SftpTab::navRemoteHome()
{
    if (!m_connected) return;
    QJsonObject o;
    o["type"] = "list_dir";
    o["path"] = ".";
    sendCmd(o);
}

void SftpTab::navRemoteRefresh()
{
    if (!m_connected) return;
    QJsonObject o;
    o["type"] = "list_dir";
    o["path"] = m_remotePath;
    sendCmd(o);
}

void SftpTab::navRemoteTo(const QString &path)
{
    if (!m_connected) return;
    QJsonObject o;
    o["type"] = "list_dir";
    o["path"] = path;
    sendCmd(o);
}

void SftpTab::activateLocal(QTreeWidgetItem *item)
{
    if (!item) return;
    bool isDir = item->data(0, Qt::UserRole + 1).toBool();
    QString name = item->data(0, Qt::UserRole).toString();
    if (!isDir) return;
    QDir d(m_localPath);
    if (d.cd(name)) {
        m_localPath = d.absolutePath();
        rebuildLocalList();
    }
}

void SftpTab::activateRemote(QTreeWidgetItem *item)
{
    if (!item || !m_connected) return;
    bool isDir = item->data(0, Qt::UserRole + 1).toBool();
    QString name = item->data(0, Qt::UserRole).toString();
    if (!isDir) return;
    QString p = remoteJoin(m_remotePath, name);
    QJsonObject o;
    o["type"] = "list_dir";
    o["path"] = p;
    sendCmd(o);
}

// ── Transfers ──
void SftpTab::doUpload()
{
    if (!m_connected) return;
    QStringList names = selectedNames(m_localTree);
    if (names.isEmpty()) return;

    setTransfer(
        names.size() == 1
            ? "Uploading " + names.first() + "..."
            : QString("Uploading %1 items...").arg(names.size())
    );

    QDir dir(m_localPath);
    for (const QString &name : names) {
        QJsonObject o;
        o["type"] = "upload";
        o["local"] = dir.absoluteFilePath(name);
        o["remote"] = remoteJoin(m_remotePath, name);
        sendCmd(o);
    }
}

void SftpTab::doDownload()
{
    if (!m_connected) return;
    QStringList names = selectedNames(m_remoteTree);
    if (names.isEmpty()) return;

    setTransfer(
        names.size() == 1
            ? "Downloading " + names.first() + "..."
            : QString("Downloading %1 items...").arg(names.size())
    );

    QDir dir(m_localPath);
    for (const QString &name : names) {
        QJsonObject o;
        o["type"] = "download";
        o["remote"] = remoteJoin(m_remotePath, name);
        o["local"] = dir.absoluteFilePath(name);
        sendCmd(o);
    }
}

void SftpTab::doDeleteLocal()
{
    QStringList names = selectedNames(m_localTree);
    if (names.isEmpty()) return;

    QString prompt = names.size() == 1
        ? "Delete '" + QDir(m_localPath).absoluteFilePath(names.first()) + "'?\n\nThis cannot be undone."
        : QString("Delete %1 selected local items?\n\nThis cannot be undone.").arg(names.size());

    auto reply = QMessageBox::question(this, "Delete Local",
        prompt,
        QMessageBox::Yes | QMessageBox::No);
    if (reply != QMessageBox::Yes) return;

    QStringList failed;
    QDir dir(m_localPath);
    for (const QString &name : names) {
        QString full = dir.absoluteFilePath(name);
        if (!removeLocalRecursive(full)) {
            failed << full;
        }
    }

    if (!failed.isEmpty()) {
        QMessageBox::warning(
            this,
            "Delete Local",
            failed.size() == 1
                ? "Failed to delete: " + failed.first()
                : QString("Failed to delete %1 local items.").arg(failed.size())
        );
    }
    rebuildLocalList();
}

void SftpTab::doDeleteRemote()
{
    if (!m_connected) return;
    QStringList names = selectedNames(m_remoteTree);
    if (names.isEmpty()) return;

    QString prompt = names.size() == 1
        ? "Delete '" + remoteJoin(m_remotePath, names.first()) + "' on remote?\n\nThis cannot be undone."
        : QString("Delete %1 selected remote items?\n\nThis cannot be undone.").arg(names.size());

    auto reply = QMessageBox::question(this, "Delete Remote",
        prompt,
        QMessageBox::Yes | QMessageBox::No);
    if (reply != QMessageBox::Yes) return;

    for (const QString &name : names) {
        QJsonObject o;
        o["type"] = "remove";
        o["path"] = remoteJoin(m_remotePath, name);
        sendCmd(o);
    }
    // Refresh the listing a moment later; the backend currently doesn't
    // emit a dedicated "removed" event, so trigger a relist.
    QTimer::singleShot(300, this, [this]() { navRemoteRefresh(); });
}

void SftpTab::doNewFolderLocal()
{
    bool ok = false;
    QString name = QInputDialog::getText(this, "New Folder", "Folder name:",
        QLineEdit::Normal, QString(), &ok);
    if (!ok || name.isEmpty()) return;
    QDir d(m_localPath);
    if (!d.mkdir(name)) {
        QMessageBox::warning(this, "New Folder", "Failed to create: " + name);
    }
    rebuildLocalList();
}

void SftpTab::doNewFolderRemote()
{
    if (!m_connected) return;
    bool ok = false;
    QString name = QInputDialog::getText(this, "New Remote Folder", "Folder name:",
        QLineEdit::Normal, QString(), &ok);
    if (!ok || name.isEmpty()) return;
    QJsonObject o;
    o["type"] = "mkdir";
    o["path"] = remoteJoin(m_remotePath, name);
    sendCmd(o);
    QTimer::singleShot(300, this, [this]() { navRemoteRefresh(); });
}

void SftpTab::doRenameLocal()
{
    auto sel = m_localTree->selectedItems();
    if (sel.isEmpty()) return;
    QString oldName = sel.first()->data(0, Qt::UserRole).toString();
    bool ok = false;
    QString newName = QInputDialog::getText(this, "Rename",
        "New name:", QLineEdit::Normal, oldName, &ok);
    if (!ok || newName.isEmpty() || newName == oldName) return;
    QDir d(m_localPath);
    if (!d.rename(oldName, newName)) {
        QMessageBox::warning(this, "Rename", "Failed to rename.");
    }
    rebuildLocalList();
}

void SftpTab::doRenameRemote()
{
    if (!m_connected) return;
    auto sel = m_remoteTree->selectedItems();
    if (sel.isEmpty()) return;
    QString oldName = sel.first()->data(0, Qt::UserRole).toString();
    bool ok = false;
    QString newName = QInputDialog::getText(this, "Rename Remote",
        "New name:", QLineEdit::Normal, oldName, &ok);
    if (!ok || newName.isEmpty() || newName == oldName) return;
    QJsonObject o;
    o["type"] = "rename";
    o["from"] = remoteJoin(m_remotePath, oldName);
    o["to"] = remoteJoin(m_remotePath, newName);
    sendCmd(o);
    QTimer::singleShot(300, this, [this]() { navRemoteRefresh(); });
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
        auto *sshBtn = new QPushButton("SSH");
        auto *sftpBtn = new QPushButton("SFTP");
        auto *editBtn = new QPushButton("Edit");
        auto *delBtn = new QPushButton("Del");

        sshBtn->setProperty("primary", true);
        // Override the native style's enforced minimum button width
        // (Breeze/Fusion reserve ~80px) so these tight action buttons
        // only take the space their labels need.
        for (QPushButton *b : {sshBtn, sftpBtn, editBtn, delBtn}) {
            b->setFixedHeight(24);
            b->setMinimumWidth(0);
            QSize hint = b->fontMetrics().size(Qt::TextShowMnemonic, b->text());
            b->setFixedWidth(hint.width() + 20);
        }

        connect(sshBtn, &QPushButton::clicked, this, [this, realIndex]() { onConnectSsh(realIndex); });
        connect(sftpBtn, &QPushButton::clicked, this, [this, realIndex]() { onConnectSftp(realIndex); });
        connect(editBtn, &QPushButton::clicked, this, [this, realIndex]() { onEditConnection(realIndex); });
        connect(delBtn, &QPushButton::clicked, this, [this, realIndex]() { onDeleteConnection(realIndex); });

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

void MainWindow::showConnectionDialog(int editIndex)
{
    bool isEdit = (editIndex >= 0);
    auto *dlg = new QDialog(this);
    dlg->setWindowTitle(isEdit ? "Edit Connection" : "Add Connection");
    dlg->resize(450, 320);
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

        QString result = m_controller->save_connection(
            name, host, port, user, useCloudflare, authMethod, keyIndex, editIndex);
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
    if (slaveFd >= 0) {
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
        QString sessionId = m_tabSessions[tabIndex];
        m_controller->disconnect_session(sessionId);
        m_sessionSlaveFds.remove(sessionId);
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
    QString eventsJson = m_controller->poll_events();
    if (eventsJson.isEmpty()) return;

    QByteArray jsonBytes = eventsJson.toUtf8();
    QJsonDocument doc = QJsonDocument::fromJson(jsonBytes);
    if (!doc.isArray()) return;

    // Batch terminal data per session to minimize write() calls
    QMap<QString, QByteArray> pendingData;

    QJsonArray events = doc.array();
    for (const auto &eventVal : events) {
        QJsonObject event = eventVal.toObject();
        QString session = event["session"].toString();
        QString type = event["type"].toString();

        if (type == "data" && m_sessionSlaveFds.contains(session)) {
            QByteArray b64 = event["data"].toString().toUtf8();
            QByteArray decoded = QByteArray::fromBase64(b64);
            pendingData[session].append(decoded);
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

    // Write SSH data to the PTY slave fd — flows through the PTY to
    // QTermWidget's internal emulation and display.
    for (auto it = pendingData.begin(); it != pendingData.end(); ++it) {
        int fd = m_sessionSlaveFds.value(it.key(), -1);
        if (fd < 0 || it.value().isEmpty()) continue;
        const char *ptr = it.value().constData();
        int remaining = it.value().size();
        while (remaining > 0) {
            ssize_t written = ::write(fd, ptr, remaining);
            if (written <= 0) break;
            ptr += written;
            remaining -= written;
        }
    }
}

// Entry point called from Rust main()
extern "C" int krustyssh_run_qt(int argc, char **argv)
{
    QApplication app(argc, argv);
    app.setApplicationName("krustyssh");
    app.setApplicationVersion("4.2.0");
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

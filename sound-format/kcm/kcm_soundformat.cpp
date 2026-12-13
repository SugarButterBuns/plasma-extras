/*
    SPDX-License-Identifier: GPL-2.0-or-later
*/

#include "kcm_soundformat.h"

#include <KConfigGroup>
#include <KLocalizedString>
#include <KPluginFactory>
#include <KSharedConfig>

#include <QDir>
#include <QFile>
#include <QSaveFile>
#include <QStandardPaths>

#include <algorithm>
#include <chrono>

K_PLUGIN_CLASS_WITH_JSON(SoundFormatKcm, "kcm_soundformat.json")

using namespace Qt::StringLiterals;
using namespace std::chrono_literals;

namespace
{
constexpr auto checkInterval = 500ms;
constexpr int maxChecks = 16; // 8 seconds

QString readFile(const QString &path)
{
    QFile file(path);
    return file.open(QIODevice::ReadOnly) ? QString::fromUtf8(file.readAll()) : QString();
}

QList<Device> readDevices()
{
    QProcess dump;
    dump.start(u"pw-dump"_s, {u"--no-colors"_s});
    if (!dump.waitForFinished(5000)) {
        return {};
    }
    return Formats::parseDump(dump.readAllStandardOutput());
}

QList<Format> usbFormats(const Device &device)
{
    const QString stream = readFile(u"/proc/asound/card%1/stream%2"_s.arg(device.card).arg(device.pcm));
    return Formats::parseUsbStream(stream, device.output, device.channels);
}

QString label(const Format &format)
{
    return i18nc("@item:inlistbox bit depth and sample rate", "%1 bit, %2 Hz", format.bits, QString::number(format.rate));
}

// The formats to list for a device: the supported ones, plus the picked one if it isn't among them
QList<Format> optionsFor(const DeviceModel::Row &row)
{
    QList<Format> options = row.device.formats;
    if (row.choice.isValid() && !options.contains(row.choice)) {
        options << row.choice;
    }
    return options;
}

QString statusOf(const Device &device)
{
    const QString path = u"/proc/asound/card%1/pcm%2%3/sub0/hw_params"_s.arg(device.card).arg(device.pcm).arg(device.output ? u'p' : u'c');
    Format format = Formats::parseHwParams(readFile(path));
    if (!format.isValid()) {
        return i18nc("@info:status of a sound device", "Not in use");
    }
    if (const auto index = device.formats.indexOf(format); index >= 0) {
        format = device.formats.at(index); // Knows the real bit depth
    }
    return i18nc("@info:status of a sound device, %1 is like '24 bit, 96000 Hz'", "In use at %1", label(format));
}

KConfigGroup configGroup(const QString &name)
{
    return KSharedConfig::openConfig(u"soundformatrc"_s)->group(name);
}

QString rulesPath()
{
    return QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation) + "/wireplumber/wireplumber.conf.d/90-sound-format.conf"_L1;
}
}

int DeviceModel::rowCount(const QModelIndex &parent) const
{
    return parent.isValid() ? 0 : m_rows.size();
}

QVariant DeviceModel::data(const QModelIndex &index, int role) const
{
    if (!checkIndex(index, CheckIndexOption::IndexIsValid)) {
        return {};
    }
    const Row &row = m_rows.at(index.row());
    switch (role) {
    case DescriptionRole:
        return row.device.description;
    case OutputRole:
        return row.device.output;
    case OptionsRole: {
        QStringList labels{i18nc("@item:inlistbox let the system pick the sound format", "Automatic")};
        for (const Format &format : optionsFor(row)) {
            labels << label(format);
        }
        return labels;
    }
    case CurrentIndexRole:
        return row.choice.isValid() ? optionsFor(row).indexOf(row.choice) + 1 : 0;
    case StatusRole:
        return row.status;
    }
    return {};
}

QHash<int, QByteArray> DeviceModel::roleNames() const
{
    return {
        {DescriptionRole, "description"},
        {OutputRole, "output"},
        {OptionsRole, "options"},
        {CurrentIndexRole, "currentOption"},
        {StatusRole, "status"},
    };
}

const QList<DeviceModel::Row> &DeviceModel::rows() const
{
    return m_rows;
}

void DeviceModel::setRows(const QList<Row> &rows)
{
    beginResetModel();
    m_rows = rows;
    endResetModel();
}

void DeviceModel::setChoice(int row, const Format &choice)
{
    m_rows[row].choice = choice;
    Q_EMIT dataChanged(index(row), index(row), {CurrentIndexRole});
}

void DeviceModel::updateStatus()
{
    for (int i = 0; i < m_rows.size(); ++i) {
        if (const QString status = statusOf(m_rows.at(i).device); status != m_rows.at(i).status) {
            m_rows[i].status = status;
            Q_EMIT dataChanged(index(i), index(i), {StatusRole});
        }
    }
}

SoundFormatKcm::SoundFormatKcm(QObject *parent, const KPluginMetaData &data)
    : KQuickConfigModule(parent, data)
{
    setButtons(Apply | Default);

    m_checkTimer.setInterval(checkInterval);
    connect(&m_checkTimer, &QTimer::timeout, this, &SoundFormatKcm::checkDevices);

    connect(&m_restart, &QProcess::finished, this, [this](int exitCode, QProcess::ExitStatus status) {
        restartFinished(status == QProcess::NormalExit && exitCode == 0);
    });
    connect(&m_restart, &QProcess::errorOccurred, this, [this](QProcess::ProcessError error) {
        if (error == QProcess::FailedToStart) {
            restartFinished(false);
        }
    });
}

SoundFormatKcm::~SoundFormatKcm()
{
    // Closing the window right after applying mustn't cut the restart short
    m_restart.disconnect(this);
    m_restart.waitForFinished(5000);
}

DeviceModel *SoundFormatKcm::devices()
{
    return &m_devices;
}

bool SoundFormatKcm::isBusy() const
{
    return m_busy;
}

QString SoundFormatKcm::error() const
{
    return m_error;
}

void SoundFormatKcm::choose(int row, int option)
{
    const auto &rows = m_devices.rows();
    if (m_busy || row < 0 || row >= rows.size()) {
        return;
    }
    m_devices.setChoice(row, option > 0 ? optionsFor(rows.at(row)).value(option - 1) : Format());
    updateState();
}

void SoundFormatKcm::updateStatus()
{
    if (!m_busy) {
        m_devices.updateStatus();
    }
}

void SoundFormatKcm::load()
{
    if (m_busy) {
        return;
    }
    KQuickConfigModule::load();
    setError({});

    m_saved.clear();
    const KConfigGroup devices = configGroup(u"Devices"_s);
    for (const QString &name : devices.keyList()) {
        if (const Format format = Formats::fromString(devices.readEntry(name)); format.isValid()) {
            m_saved.insert(name, format);
        }
    }
    m_supported.clear();
    const KConfigGroup supported = configGroup(u"Supported"_s);
    for (const QString &name : supported.keyList()) {
        for (const QString &format : supported.readEntry(name, QStringList())) {
            m_supported[name] << Formats::fromString(format);
        }
    }
    showDevices(readDevices());
}

void SoundFormatKcm::showDevices(const QList<Device> &devices)
{
    QList<DeviceModel::Row> rows;
    for (Device device : devices) {
        // While a format is forced, PipeWire only lists that one
        if (const auto usb = usbFormats(device); !usb.isEmpty()) {
            device.formats = usb;
        } else if (m_saved.contains(device.name) && m_supported.contains(device.name)) {
            device.formats = m_supported.value(device.name);
        }
        rows << DeviceModel::Row{device, m_saved.value(device.name), statusOf(device)};
    }
    m_devices.setRows(rows);
    updateState();
}

void SoundFormatKcm::defaults()
{
    if (m_busy) {
        return;
    }
    KQuickConfigModule::defaults();
    for (int i = 0; i < m_devices.rows().size(); ++i) {
        m_devices.setChoice(i, {});
    }
    updateState();
}

void SoundFormatKcm::updateState()
{
    const auto &rows = m_devices.rows();
    setNeedsSave(std::ranges::any_of(rows, [this](const DeviceModel::Row &row) {
        return !(row.choice == m_saved.value(row.device.name));
    }));
    setRepresentsDefaults(std::ranges::none_of(rows, [](const DeviceModel::Row &row) {
        return row.choice.isValid();
    }));
}

void SoundFormatKcm::save()
{
    if (m_busy) {
        return;
    }
    m_previous = m_saved;
    m_expected.clear();
    m_changed.clear();
    for (const DeviceModel::Row &row : m_devices.rows()) {
        const QString &name = row.device.name;
        m_expected << name;
        if (row.choice == m_saved.value(name)) {
            continue;
        }
        m_changed << name;
        if (row.choice.isValid()) {
            m_saved.insert(name, row.choice);
            m_supported.insert(name, row.device.formats);
        } else {
            m_saved.remove(name);
            m_supported.remove(name);
        }
    }
    if (m_changed.isEmpty()) {
        return;
    }

    setError({});
    if (!write()) {
        m_saved = m_previous;
        write();
        setError(i18n("The settings couldn't be saved in %1.", rulesPath()));
        updateState();
        return;
    }
    KQuickConfigModule::save();
    m_undoing = false;
    setBusy(true);
    restartAudio();
}

bool SoundFormatKcm::write()
{
    KConfigGroup devices = configGroup(u"Devices"_s);
    KConfigGroup supported = configGroup(u"Supported"_s);
    devices.deleteGroup();
    supported.deleteGroup();
    for (auto it = m_saved.cbegin(); it != m_saved.cend(); ++it) {
        devices.writeEntry(it.key(), Formats::toString(*it));
        QStringList formats;
        for (const Format &format : m_supported.value(it.key())) {
            formats << Formats::toString(format);
        }
        supported.writeEntry(it.key(), formats);
    }
    if (!devices.config()->syncNow()) {
        return false;
    }

    const QString path = rulesPath();
    if (m_saved.isEmpty()) {
        return !QFile::exists(path) || QFile::remove(path);
    }
    QSaveFile file(path);
    return QDir().mkpath(QFileInfo(path).path()) && file.open(QIODevice::WriteOnly) && file.write(Formats::toRules(m_saved).toUtf8()) > 0
        && file.commit();
}

// WirePlumber opens the sound devices, and reads its rules when it starts.
// PipeWire and the apps playing sound keep running.
void SoundFormatKcm::restartAudio()
{
    m_restart.start(u"systemctl"_s, {u"--user"_s, u"restart"_s, u"wireplumber.service"_s});
}

void SoundFormatKcm::restartFinished(bool ok)
{
    if (ok) {
        m_checks = 0;
        m_checkTimer.start();
    } else if (m_undoing) {
        finish();
    } else {
        undo(m_changed, i18n("The sound system couldn't be restarted, so nothing was changed."));
    }
}

void SoundFormatKcm::checkDevices()
{
    QSet<QString> missing = m_expected;
    for (const Device &device : readDevices()) {
        // A device that was given a format it can't use comes back without any
        if (!m_changed.contains(device.name) || !device.formats.isEmpty()) {
            missing.remove(device.name);
        }
    }
    if (!missing.isEmpty() && ++m_checks < maxChecks) {
        return;
    }
    m_checkTimer.stop();

    const QSet<QString> failed = missing & m_changed;
    if (failed.isEmpty() || m_undoing) {
        finish();
        return;
    }
    QStringList names;
    for (const DeviceModel::Row &row : m_devices.rows()) {
        if (failed.contains(row.device.name)) {
            names << row.device.description;
        }
    }
    undo(failed, i18n("These devices didn't accept the new format, so they were switched back: %1", names.join(", "_L1)));
}

void SoundFormatKcm::undo(const QSet<QString> &names, const QString &error)
{
    for (const QString &name : names) {
        if (m_previous.contains(name)) {
            m_saved.insert(name, m_previous.value(name));
        } else {
            m_saved.remove(name);
        }
    }
    m_undoing = true;
    write();
    setError(error);
    restartAudio();
}

void SoundFormatKcm::finish()
{
    showDevices(readDevices());
    setBusy(false);
}

void SoundFormatKcm::setBusy(bool busy)
{
    if (m_busy != busy) {
        m_busy = busy;
        Q_EMIT busyChanged();
    }
}

void SoundFormatKcm::setError(const QString &error)
{
    if (m_error != error) {
        m_error = error;
        Q_EMIT errorChanged();
    }
}

#include "kcm_soundformat.moc"

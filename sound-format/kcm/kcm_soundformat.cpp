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
#include <cmath>
#include <numbers>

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

LiveStream readLive(const Device &device)
{
    const QString dir = u"/proc/asound/card%1/pcm%2%3/sub0/"_s.arg(device.card).arg(device.pcm).arg(device.output ? u'p' : u'c');
    LiveStream live = Formats::parseLive(readFile(dir + "hw_params"_L1), readFile(dir + "status"_L1));
    if (const auto index = device.formats.indexOf(live.format); index >= 0) {
        live.format = device.formats.at(index); // Knows the real bit depth
    }
    return live;
}

QString statusOf(const LiveStream &live)
{
    if (live.running) {
        return i18nc("@info:status of a sound device", "In use");
    }
    return live.isOpen() ? i18nc("@info:status of a sound device that's open but silent", "Idle") : i18nc("@info:status of a sound device", "Not in use");
}

// One second of stereo sound: a soft beep, then silence
QByteArray testSound()
{
    constexpr int rate = 48000;
    constexpr int beep = rate / 4;
    QList<float> samples(rate * 2, 0.0f);
    for (int i = 0; i < beep; ++i) {
        const double time = double(i) / rate;
        const double fade = std::sin(std::numbers::pi * i / beep); // In and out, so it doesn't click
        samples[i * 2] = samples[i * 2 + 1] = float(0.1 * fade * std::sin(2 * std::numbers::pi * 660 * time));
    }
    return QByteArray(reinterpret_cast<const char *>(samples.constData()), samples.size() * sizeof(float));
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
    case NameRole:
        return row.device.name;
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
        return statusOf(row.live);
    case RunningRole:
        return row.live.running;
    case BitDepthRole:
        return row.live.format.bits > 0 ? i18nc("@info bit depth", "%1 bit", row.live.format.bits) : QString();
    case RateRole:
        return row.live.format.rate > 0 ? i18nc("@info sample rate", "%1 Hz", QString::number(row.live.format.rate)) : QString();
    case ChannelsRole:
        return row.live.channels > 0 ? i18nc("@info number of sound channels", "%1 ch", row.live.channels) : QString();
    case AlsaNameRole:
        return row.live.alsaName;
    }
    return {};
}

QHash<int, QByteArray> DeviceModel::roleNames() const
{
    return {
        {NameRole, "name"},
        {DescriptionRole, "description"},
        {OutputRole, "output"},
        {OptionsRole, "options"},
        {CurrentIndexRole, "currentOption"},
        {StatusRole, "status"},
        {RunningRole, "running"},
        {BitDepthRole, "bitDepth"},
        {RateRole, "rate"},
        {ChannelsRole, "channels"},
        {AlsaNameRole, "alsaName"},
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

void DeviceModel::updateLive()
{
    for (int i = 0; i < m_rows.size(); ++i) {
        const LiveStream live = readLive(m_rows.at(i).device);
        if (live != m_rows.at(i).live) {
            m_rows[i].live = live;
            Q_EMIT dataChanged(index(i), index(i), {StatusRole, RunningRole, BitDepthRole, RateRole, ChannelsRole, AlsaNameRole});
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

    // Keeps the test sound going until it's stopped
    connect(&m_test, &QProcess::bytesWritten, this, [this] {
        static const QByteArray sound = testSound();
        if (m_test.bytesToWrite() < sound.size()) {
            m_test.write(sound);
        }
    });
    connect(&m_test, &QProcess::stateChanged, this, [this](QProcess::ProcessState state) {
        // stopTest() clears the device first, so this is only for when the player quits by itself
        if (state == QProcess::NotRunning && !m_testDevice.isEmpty()) {
            stopTest();
            setError(i18n("The test sound couldn't be played."));
        }
    });
}

SoundFormatKcm::~SoundFormatKcm()
{
    // Closing the window right after applying mustn't cut the restart short
    m_restart.disconnect(this);
    m_restart.waitForFinished(5000);

    m_test.disconnect(this);
    m_test.kill();
    m_test.waitForFinished(1000);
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

QString SoundFormatKcm::testDevice() const
{
    return m_testDevice;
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

void SoundFormatKcm::updateLive()
{
    m_devices.updateLive();
}

void SoundFormatKcm::toggleTest(const QString &device)
{
    if (m_busy) {
        return;
    }
    const bool stop = device == m_testDevice;
    stopTest();
    if (!stop) {
        setError({});
        startTest(device);
    }
}

void SoundFormatKcm::startTest(const QString &device)
{
    m_testDevice = device;
    Q_EMIT testDeviceChanged();
    m_test.start(u"pw-cat"_s,
                 {u"--playback"_s, u"--raw"_s, u"--format=f32"_s, u"--rate=48000"_s, u"--channels=2"_s, u"--target="_s + device, u"-"_s});
    m_test.write(testSound());
}

void SoundFormatKcm::stopTest()
{
    if (!m_testDevice.isEmpty()) {
        m_testDevice.clear();
        Q_EMIT testDeviceChanged();
    }
    m_test.kill();
    m_test.waitForFinished(1000);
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
        rows << DeviceModel::Row{device, m_saved.value(device.name), readLive(device)};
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
            m_saved.remove(name); // Not from m_supported, in case this is undone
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
    m_testAfterApplying = m_testDevice;
    stopTest();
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
    if (!m_testAfterApplying.isEmpty()) {
        startTest(m_testAfterApplying);
        m_testAfterApplying.clear();
    }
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

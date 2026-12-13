/*
    SPDX-License-Identifier: GPL-2.0-or-later
*/

#pragma once

#include "formats.h"

#include <KQuickConfigModule>

#include <QAbstractListModel>
#include <QProcess>
#include <QSet>
#include <QTimer>

// The connected sound devices and the format picked for each
class DeviceModel : public QAbstractListModel
{
    Q_OBJECT

public:
    enum Roles {
        DescriptionRole = Qt::UserRole + 1,
        OutputRole,
        OptionsRole,
        CurrentIndexRole,
        StatusRole,
    };

    struct Row {
        Device device;
        Format choice; // Invalid means automatic
        QString status;
    };

    using QAbstractListModel::QAbstractListModel;

    int rowCount(const QModelIndex &parent = {}) const override;
    QVariant data(const QModelIndex &index, int role) const override;
    QHash<int, QByteArray> roleNames() const override;

    const QList<Row> &rows() const;
    void setRows(const QList<Row> &rows);
    void setChoice(int row, const Format &choice);
    void updateStatus();

private:
    QList<Row> m_rows;
};

class SoundFormatKcm : public KQuickConfigModule
{
    Q_OBJECT

    Q_PROPERTY(DeviceModel *devices READ devices CONSTANT)
    Q_PROPERTY(bool busy READ isBusy NOTIFY busyChanged)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)

public:
    SoundFormatKcm(QObject *parent, const KPluginMetaData &data);
    ~SoundFormatKcm() override;

    DeviceModel *devices();
    bool isBusy() const;
    QString error() const;

    // Picks an entry from a device's options; 0 is automatic
    Q_INVOKABLE void choose(int row, int option);
    Q_INVOKABLE void updateStatus();

    void load() override;
    void save() override;
    void defaults() override;

Q_SIGNALS:
    void busyChanged();
    void errorChanged();

private:
    void showDevices(const QList<Device> &devices);
    void updateState();
    bool write();
    void restartAudio();
    void restartFinished(bool ok);
    void checkDevices();
    void undo(const QSet<QString> &names, const QString &error);
    void finish();
    void setBusy(bool busy);
    void setError(const QString &error);

    DeviceModel m_devices;
    QMap<QString, Format> m_saved; // By device name, including disconnected devices
    QMap<QString, QList<Format>> m_supported; // What a device supported before a format was forced

    // While applying
    QMap<QString, Format> m_previous;
    QSet<QString> m_expected; // Devices that have to come back
    QSet<QString> m_changed; // The ones that also have to accept their new format
    QProcess m_restart;
    QTimer m_checkTimer;
    int m_checks = 0;
    bool m_undoing = false;
    bool m_busy = false;
    QString m_error;
};

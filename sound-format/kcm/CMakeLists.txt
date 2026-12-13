# SPDX-License-Identifier: GPL-2.0-or-later
kcmutils_add_qml_kcm(kcm_soundformat SOURCES kcm_soundformat.cpp formats.cpp)
target_link_libraries(kcm_soundformat PRIVATE
    Qt6::Core
    KF6::ConfigCore
    KF6::CoreAddons
    KF6::I18n
    KF6::KCMUtilsQuick
)

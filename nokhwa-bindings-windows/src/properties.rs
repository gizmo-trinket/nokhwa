/*
 * Copyright 2022 l1npengtul <l1npengtul@protonmail.com> / The Nokhwa Contributors
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

//! The camera properties Media Foundation offers through `IAMVideoProcAmp` and
//! `IAMCameraControl`, and how they become [`CameraControl`]s.
//!
//! Plain data and arithmetic, with no Windows calls, so that it builds and is tested on every
//! platform. The Windows module reads the numbers from the camera and hands them here.

use nokhwa_core::error::NokhwaError;
use nokhwa_core::types::{
    CameraControl, ControlMenuItem, ControlValueDescription, ControlValueSetter,
    KnownCameraControl, KnownCameraControlFlag, KsControlId, KsPropertySet,
};

/// `CameraControl_Flags_Auto` / `VideoProcAmp_Flags_Auto`: the camera sets the property itself.
pub const FLAG_AUTO: i32 = 0x1;
/// `CameraControl_Flags_Manual` / `VideoProcAmp_Flags_Manual`: the camera keeps the value set.
pub const FLAG_MANUAL: i32 = 0x2;

/// `VideoProcAmp_ColorEnable`, which earlier versions took as `KnownCameraControl::Other(6)`.
const LEGACY_COLOR_ENABLE_ID: u128 = 6;

/// `VideoProcAmp_PowerlineFrequency` (`KSPROPERTY_VIDEOPROCAMP_POWERLINE_FREQUENCY`).
pub const PROCAMP_POWERLINE_FREQUENCY: u8 = 13;
/// `KSPROPERTY_CAMERACONTROL_AUTO_EXPOSURE_PRIORITY`: whether the camera may lower the frame
/// rate to lengthen the exposure.
pub const CAMERA_AUTO_EXPOSURE_PRIORITY: u8 = 19;

/// What `GetRange` reports about a property.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PropertyRange {
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub default: i32,
    /// The modes the property supports: [`FLAG_AUTO`], [`FLAG_MANUAL`] or both.
    pub capabilities: i32,
}

/// What `Get` reports about a property.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct PropertyReading {
    pub value: i32,
    /// The mode the property is in: [`FLAG_AUTO`] or [`FLAG_MANUAL`].
    pub flags: i32,
}

impl PropertyRange {
    #[must_use]
    pub fn supports_auto(&self) -> bool {
        self.capabilities & FLAG_AUTO != 0
    }

    #[must_use]
    pub fn supports_manual(&self) -> bool {
        self.capabilities & FLAG_MANUAL != 0
    }
}

impl PropertyReading {
    #[must_use]
    pub fn is_auto(&self) -> bool {
        self.flags & FLAG_AUTO != 0
    }
}

/// The properties to list, in order: every `VideoProcAmp` property (0 to 13) and every
/// `CameraControl` property (0 to 19) that holds a single absolute value. Left out: the relative
/// and combined ones (`PanTilt`, the `*Relative` properties) and `WhiteBalanceComponent`, which
/// is two values.
pub fn listed_properties() -> impl Iterator<Item = KsControlId> {
    let proc_amp = (0..=13)
        .filter(|id| *id != 12)
        .map(|id| KsControlId::value(KsPropertySet::VideoProcAmp, id));
    let camera = (0..=19)
        .filter(|id| !(9..=17).contains(id))
        .map(|id| KsControlId::value(KsPropertySet::CameraControl, id));
    proc_amp.chain(camera)
}

/// The property's name, as Windows' documentation gives it.
#[must_use]
pub fn property_name(set: KsPropertySet, property: u8) -> &'static str {
    match (set, property) {
        (KsPropertySet::VideoProcAmp, 0) => "Brightness",
        (KsPropertySet::VideoProcAmp, 1) => "Contrast",
        (KsPropertySet::VideoProcAmp, 2) => "Hue",
        (KsPropertySet::VideoProcAmp, 3) => "Saturation",
        (KsPropertySet::VideoProcAmp, 4) => "Sharpness",
        (KsPropertySet::VideoProcAmp, 5) => "Gamma",
        (KsPropertySet::VideoProcAmp, 6) => "Color Enable",
        (KsPropertySet::VideoProcAmp, 7) => "White Balance",
        (KsPropertySet::VideoProcAmp, 8) => "Backlight Compensation",
        (KsPropertySet::VideoProcAmp, 9) => "Gain",
        (KsPropertySet::VideoProcAmp, 10) => "Digital Multiplier",
        (KsPropertySet::VideoProcAmp, 11) => "Digital Multiplier Limit",
        (KsPropertySet::VideoProcAmp, 12) => "White Balance Component",
        (KsPropertySet::VideoProcAmp, 13) => "Power Line Frequency",
        (KsPropertySet::CameraControl, 0) => "Pan",
        (KsPropertySet::CameraControl, 1) => "Tilt",
        (KsPropertySet::CameraControl, 2) => "Roll",
        (KsPropertySet::CameraControl, 3) => "Zoom",
        (KsPropertySet::CameraControl, 4) => "Exposure",
        (KsPropertySet::CameraControl, 5) => "Iris",
        (KsPropertySet::CameraControl, 6) => "Focus",
        (KsPropertySet::CameraControl, 7) => "Scan Mode",
        (KsPropertySet::CameraControl, 8) => "Privacy",
        (KsPropertySet::CameraControl, 9) => "Pan Tilt",
        (KsPropertySet::CameraControl, 10) => "Pan Relative",
        (KsPropertySet::CameraControl, 11) => "Tilt Relative",
        (KsPropertySet::CameraControl, 12) => "Roll Relative",
        (KsPropertySet::CameraControl, 13) => "Zoom Relative",
        (KsPropertySet::CameraControl, 14) => "Exposure Relative",
        (KsPropertySet::CameraControl, 15) => "Iris Relative",
        (KsPropertySet::CameraControl, 16) => "Focus Relative",
        (KsPropertySet::CameraControl, 17) => "Pan Tilt Relative",
        (KsPropertySet::CameraControl, 18) => "Focal Length",
        (KsPropertySet::CameraControl, 19) => "Auto Exposure Priority",
        _ => "Unknown",
    }
}

/// The named [`KnownCameraControl`]s and the properties they stand for.
const NAMED: [(KnownCameraControl, KsPropertySet, u8); 15] = [
    (
        KnownCameraControl::Brightness,
        KsPropertySet::VideoProcAmp,
        0,
    ),
    (KnownCameraControl::Contrast, KsPropertySet::VideoProcAmp, 1),
    (KnownCameraControl::Hue, KsPropertySet::VideoProcAmp, 2),
    (
        KnownCameraControl::Saturation,
        KsPropertySet::VideoProcAmp,
        3,
    ),
    (
        KnownCameraControl::Sharpness,
        KsPropertySet::VideoProcAmp,
        4,
    ),
    (KnownCameraControl::Gamma, KsPropertySet::VideoProcAmp, 5),
    (
        KnownCameraControl::WhiteBalance,
        KsPropertySet::VideoProcAmp,
        7,
    ),
    (
        KnownCameraControl::BacklightComp,
        KsPropertySet::VideoProcAmp,
        8,
    ),
    (KnownCameraControl::Gain, KsPropertySet::VideoProcAmp, 9),
    (KnownCameraControl::Pan, KsPropertySet::CameraControl, 0),
    (KnownCameraControl::Tilt, KsPropertySet::CameraControl, 1),
    (KnownCameraControl::Zoom, KsPropertySet::CameraControl, 3),
    (
        KnownCameraControl::Exposure,
        KsPropertySet::CameraControl,
        4,
    ),
    (KnownCameraControl::Iris, KsPropertySet::CameraControl, 5),
    (KnownCameraControl::Focus, KsPropertySet::CameraControl, 6),
];

/// The control a property is reported as: its [`KnownCameraControl`] name if it has one,
/// otherwise [`KnownCameraControl::Other`] with the [`KsControlId`]. An automatic-mode control
/// is always `Other`.
#[must_use]
pub fn control_for(id: KsControlId) -> KnownCameraControl {
    if !id.auto {
        if let Some((known, _, _)) = NAMED
            .iter()
            .find(|(_, set, property)| *set == id.set && *property == id.property)
        {
            return *known;
        }
    }
    id.to_control()
}

/// The property a control stands for, or `None` if it isn't a Media Foundation property.
#[must_use]
pub fn property_for(control: KnownCameraControl) -> Option<KsControlId> {
    match control {
        KnownCameraControl::Other(LEGACY_COLOR_ENABLE_ID) => {
            Some(KsControlId::value(KsPropertySet::VideoProcAmp, 6))
        }
        KnownCameraControl::Other(id) => KsControlId::from_id(id),
        known => NAMED
            .iter()
            .find(|(named, _, _)| *named == known)
            .map(|(_, set, property)| KsControlId::value(*set, *property)),
    }
}

/// Whether the property is an on/off switch.
fn is_on_off(id: KsControlId, range: &PropertyRange) -> bool {
    let known_on_off = matches!(
        (id.set, id.property),
        (KsPropertySet::VideoProcAmp, 6 | 8)
            | (
                KsPropertySet::CameraControl,
                8 | CAMERA_AUTO_EXPOSURE_PRIORITY
            )
    );
    known_on_off && range.min == 0 && range.max == 1
}

/// The choices of power line frequency that lie in the camera's range.
fn power_line_frequency_items(range: &PropertyRange) -> Vec<ControlMenuItem> {
    [(0, "Disabled"), (1, "50 Hz"), (2, "60 Hz"), (3, "Auto")]
        .into_iter()
        .filter(|(value, _)| (range.min..=range.max).contains(value))
        .map(|(value, name)| ControlMenuItem::new(i64::from(value), name))
        .collect()
}

/// The [`CameraControl`] for a property, from what the camera reports about it.
///
/// - A value control is active (settable) whatever the mode: setting a value puts the property
///   into manual mode, as it always has. Its flags say which mode it is in: `Automatic` or
///   `Manual`.
/// - An automatic-mode control (`id.auto`) is on/off: on if the property is in automatic mode.
///   It is read-only unless the property supports both modes. Its default is on if the property
///   supports automatic mode (cameras start in it; Windows reports no default mode).
#[must_use]
pub fn describe(
    id: KsControlId,
    range: &PropertyRange,
    reading: &PropertyReading,
) -> CameraControl {
    let name = property_name(id.set, id.property);
    let mode_flag = if reading.is_auto() {
        KnownCameraControlFlag::Automatic
    } else {
        KnownCameraControlFlag::Manual
    };

    if id.auto {
        let mut flags = vec![mode_flag];
        if !(range.supports_auto() && range.supports_manual()) {
            flags.push(KnownCameraControlFlag::ReadOnly);
        }
        return CameraControl::new(
            control_for(id),
            format!("{name} (auto)"),
            ControlValueDescription::Boolean {
                value: reading.is_auto(),
                default: range.supports_auto(),
            },
            flags,
            true,
        );
    }

    let description = if is_on_off(id, range) {
        ControlValueDescription::Boolean {
            value: reading.value != 0,
            default: range.default != 0,
        }
    } else if id.set == KsPropertySet::VideoProcAmp && id.property == PROCAMP_POWERLINE_FREQUENCY {
        ControlValueDescription::Menu {
            value: i64::from(reading.value),
            default: i64::from(range.default),
            items: power_line_frequency_items(range),
        }
    } else {
        ControlValueDescription::IntegerRange {
            min: i64::from(range.min),
            max: i64::from(range.max),
            value: i64::from(reading.value),
            step: i64::from(range.step),
            default: i64::from(range.default),
        }
    };

    let mut flags = vec![mode_flag];
    if !range.supports_manual() {
        flags.push(KnownCameraControlFlag::ReadOnly);
    }
    CameraControl::new(control_for(id), name.to_string(), description, flags, true)
}

/// The value and flags to pass to `Set` to give a property `setter`.
///
/// - For a value control, the value in manual mode.
/// - For an automatic-mode control, the property's current value with [`FLAG_AUTO`] (on) or
///   [`FLAG_MANUAL`] (off). Off keeps the value the camera chose last.
///
/// # Errors
/// If the setter isn't a number or on/off, or asks for a mode the property doesn't support.
#[allow(clippy::cast_possible_truncation)]
pub fn set_arguments(
    id: KsControlId,
    range: &PropertyRange,
    current: &PropertyReading,
    setter: &ControlValueSetter,
) -> Result<(i32, i32), NokhwaError> {
    let control = control_for(id).to_string();
    let as_number = match setter {
        ControlValueSetter::Integer(i) | ControlValueSetter::EnumValue(i) => *i,
        ControlValueSetter::Boolean(b) => i64::from(*b),
        v => {
            return Err(NokhwaError::SetPropertyError {
                property: control,
                value: v.to_string(),
                error: "invalid value type: expected a number or on/off".to_string(),
            })
        }
    };

    if id.auto {
        let auto = match as_number {
            0 => false,
            1 => true,
            other => {
                return Err(NokhwaError::SetPropertyError {
                    property: control,
                    value: other.to_string(),
                    error: "an automatic mode is on (1, true) or off (0, false)".to_string(),
                })
            }
        };
        let supported = if auto {
            range.supports_auto()
        } else {
            range.supports_manual()
        };
        if !supported {
            return Err(NokhwaError::SetPropertyError {
                property: control,
                value: auto.to_string(),
                error: format!(
                    "the camera has no {} mode for this property",
                    if auto { "automatic" } else { "manual" }
                ),
            });
        }
        return Ok((current.value, if auto { FLAG_AUTO } else { FLAG_MANUAL }));
    }

    let value = i32::try_from(as_number).map_err(|_| NokhwaError::SetPropertyError {
        property: control,
        value: as_number.to_string(),
        error: "out of range".to_string(),
    })?;
    Ok((value, FLAG_MANUAL))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXPOSURE: KsControlId = KsControlId::value(KsPropertySet::CameraControl, 4);
    const EXPOSURE_AUTO: KsControlId = KsControlId::auto_mode(KsPropertySet::CameraControl, 4);

    fn exposure_range(capabilities: i32) -> PropertyRange {
        PropertyRange {
            min: -11,
            max: 1,
            step: 1,
            default: -6,
            capabilities,
        }
    }

    #[test]
    fn named_controls_round_trip() {
        for (known, set, property) in NAMED {
            let id = KsControlId::value(set, property);
            assert_eq!(control_for(id), known);
            assert_eq!(property_for(known), Some(id));
        }
    }

    #[test]
    fn unnamed_and_auto_controls_are_other_ids() {
        let power_line = KsControlId::value(KsPropertySet::VideoProcAmp, 13);
        assert_eq!(control_for(power_line), power_line.to_control());
        assert_eq!(property_for(power_line.to_control()), Some(power_line));
        assert_eq!(control_for(EXPOSURE_AUTO), EXPOSURE_AUTO.to_control());
        assert_eq!(
            property_for(EXPOSURE_AUTO.to_control()),
            Some(EXPOSURE_AUTO)
        );
        assert_eq!(
            property_for(KnownCameraControl::Other(6)),
            Some(KsControlId::value(KsPropertySet::VideoProcAmp, 6))
        );
        assert_eq!(property_for(KnownCameraControl::Other(0x009A_0902)), None);
    }

    #[test]
    fn listed_properties_include_power_line_and_priority() {
        let listed: Vec<_> = listed_properties().collect();
        assert!(listed.contains(&KsControlId::value(KsPropertySet::VideoProcAmp, 13)));
        assert!(listed.contains(&KsControlId::value(KsPropertySet::CameraControl, 19)));
        assert!(!listed.contains(&KsControlId::value(KsPropertySet::CameraControl, 10)));
        assert_eq!(listed.len(), 13 + 11);
    }

    #[test]
    fn value_control_keeps_range_and_mode() {
        let control = describe(
            EXPOSURE,
            &exposure_range(FLAG_AUTO | FLAG_MANUAL),
            &PropertyReading {
                value: -5,
                flags: FLAG_AUTO,
            },
        );
        assert_eq!(control.control(), KnownCameraControl::Exposure);
        assert!(control.active());
        assert_eq!(control.flag(), &[KnownCameraControlFlag::Automatic]);
        assert_eq!(
            control.description(),
            &ControlValueDescription::IntegerRange {
                min: -11,
                max: 1,
                value: -5,
                step: 1,
                default: -6
            }
        );
    }

    #[test]
    fn auto_control_reports_the_mode() {
        let both = exposure_range(FLAG_AUTO | FLAG_MANUAL);
        let auto = describe(
            EXPOSURE_AUTO,
            &both,
            &PropertyReading {
                value: -5,
                flags: FLAG_AUTO,
            },
        );
        assert_eq!(auto.name(), "Exposure (auto)");
        assert_eq!(auto.value(), ControlValueSetter::Boolean(true));
        assert!(!auto.flag().contains(&KnownCameraControlFlag::ReadOnly));

        let manual = describe(
            EXPOSURE_AUTO,
            &both,
            &PropertyReading {
                value: -5,
                flags: FLAG_MANUAL,
            },
        );
        assert_eq!(manual.value(), ControlValueSetter::Boolean(false));

        let auto_only = describe(
            EXPOSURE_AUTO,
            &exposure_range(FLAG_AUTO),
            &PropertyReading {
                value: -5,
                flags: FLAG_AUTO,
            },
        );
        assert!(auto_only.flag().contains(&KnownCameraControlFlag::ReadOnly));
    }

    #[test]
    fn power_line_frequency_is_a_menu() {
        let control = describe(
            KsControlId::value(KsPropertySet::VideoProcAmp, 13),
            &PropertyRange {
                min: 0,
                max: 2,
                step: 1,
                default: 2,
                capabilities: FLAG_MANUAL,
            },
            &PropertyReading {
                value: 1,
                flags: FLAG_MANUAL,
            },
        );
        assert_eq!(control.name(), "Power Line Frequency");
        assert_eq!(
            control.description(),
            &ControlValueDescription::Menu {
                value: 1,
                default: 2,
                items: vec![
                    ControlMenuItem::new(0, "Disabled"),
                    ControlMenuItem::new(1, "50 Hz"),
                    ControlMenuItem::new(2, "60 Hz"),
                ],
            }
        );
    }

    #[test]
    fn auto_exposure_priority_is_on_off() {
        let control = describe(
            KsControlId::value(KsPropertySet::CameraControl, 19),
            &PropertyRange {
                min: 0,
                max: 1,
                step: 1,
                default: 0,
                capabilities: FLAG_MANUAL,
            },
            &PropertyReading {
                value: 1,
                flags: FLAG_MANUAL,
            },
        );
        assert_eq!(control.value(), ControlValueSetter::Boolean(true));
    }

    #[test]
    fn setting_auto_keeps_the_value_and_changes_the_flag() {
        let both = exposure_range(FLAG_AUTO | FLAG_MANUAL);
        let current = PropertyReading {
            value: -7,
            flags: FLAG_MANUAL,
        };
        assert_eq!(
            set_arguments(
                EXPOSURE_AUTO,
                &both,
                &current,
                &ControlValueSetter::Boolean(true)
            )
            .unwrap(),
            (-7, FLAG_AUTO)
        );
        assert_eq!(
            set_arguments(
                EXPOSURE_AUTO,
                &both,
                &current,
                &ControlValueSetter::Integer(0)
            )
            .unwrap(),
            (-7, FLAG_MANUAL)
        );
        assert!(set_arguments(
            EXPOSURE_AUTO,
            &exposure_range(FLAG_MANUAL),
            &current,
            &ControlValueSetter::Boolean(true)
        )
        .is_err());
        assert!(set_arguments(
            EXPOSURE_AUTO,
            &both,
            &current,
            &ControlValueSetter::Integer(2)
        )
        .is_err());
    }

    #[test]
    fn setting_a_value_is_manual() {
        let both = exposure_range(FLAG_AUTO | FLAG_MANUAL);
        let current = PropertyReading {
            value: -7,
            flags: FLAG_AUTO,
        };
        assert_eq!(
            set_arguments(EXPOSURE, &both, &current, &ControlValueSetter::Integer(-4)).unwrap(),
            (-4, FLAG_MANUAL)
        );
        assert!(set_arguments(EXPOSURE, &both, &current, &ControlValueSetter::Float(1.0)).is_err());
    }
}

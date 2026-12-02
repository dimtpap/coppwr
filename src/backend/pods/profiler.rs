// Copyright 2023-2026 Dimitris Papaioannou <dimtpap@protonmail.com>
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License version 3 as published by
// the Free Software Foundation.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.
//
// SPDX-License-Identifier: GPL-3.0-only

#![allow(dead_code)]

use pipewire::spa::{self, pod::deserialize::*, utils::Fraction};

// Hack: Deserialization of structs panics if there are fields in the struct pod which have
// not been deserialized, which can happen if a PipeWire update adds fields to a struct.
fn ignore_unknown_struct_fields<'de>(
    struct_deserializer: &mut StructPodDeserializer<'de>,
) -> Result<(), DeserializeError<&'de [u8]>> {
    while let Some(_) = struct_deserializer.deserialize_field::<spa::pod::Value>()? {}
    Ok(())
}

#[derive(Debug)]
pub struct Info {
    pub counter: i64,
    pub cpu_load_fast: f32,
    pub cpu_load_medium: f32,
    pub cpu_load_slow: f32,
    pub xrun_count: i32,
}

impl<'de> PodDeserialize<'de> for Info {
    fn deserialize(
        deserializer: PodDeserializer<'de>,
    ) -> Result<(Self, DeserializeSuccess<'de>), DeserializeError<&'de [u8]>>
    where
        Self: Sized,
    {
        struct InfoVisitor;

        impl<'de> Visitor<'de> for InfoVisitor {
            type Value = Info;
            type ArrayElem = std::convert::Infallible;

            fn visit_struct(
                &self,
                struct_deserializer: &mut StructPodDeserializer<'de>,
            ) -> Result<Self::Value, DeserializeError<&'de [u8]>> {
                let val = Ok(Info {
                    counter: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    cpu_load_fast: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    cpu_load_medium: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    cpu_load_slow: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    xrun_count: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                });

                ignore_unknown_struct_fields(struct_deserializer)?;

                val
            }
        }

        deserializer.deserialize_struct(InfoVisitor)
    }
}

#[derive(Debug)]
pub struct Clock {
    pub flags: i32,
    pub id: i32,
    pub name: String,
    pub nsec: i64,
    pub rate: Fraction,
    pub position: i64,
    pub duration: i64,
    pub delay: i64,
    pub rate_diff: f64,
    pub next_nsec: i64,
    pub transport_state: Option<i32>, // Since https://gitlab.freedesktop.org/pipewire/pipewire/-/commit/ccf899a709140b79547b93d8f5eca6b9e79c5257
    pub cycle: Option<i32>, // Since https://gitlab.freedesktop.org/pipewire/pipewire/-/commit/fa1ec61cf0b1e8c07304241309c3ee5ba9268e5b
    pub xrun_duration: Option<i64>, // Since https://gitlab.freedesktop.org/pipewire/pipewire/-/commit/fa1ec61cf0b1e8c07304241309c3ee5ba9268e5b
}

impl<'de> PodDeserialize<'de> for Clock {
    fn deserialize(
        deserializer: PodDeserializer<'de>,
    ) -> Result<(Self, DeserializeSuccess<'de>), DeserializeError<&'de [u8]>>
    where
        Self: Sized,
    {
        struct ClockVisitor;

        impl<'de> Visitor<'de> for ClockVisitor {
            type Value = Clock;
            type ArrayElem = std::convert::Infallible;

            fn visit_struct(
                &self,
                struct_deserializer: &mut StructPodDeserializer<'de>,
            ) -> Result<Self::Value, DeserializeError<&'de [u8]>> {
                let val = Ok(Clock {
                    flags: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    id: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    name: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    nsec: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    rate: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    position: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    duration: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    delay: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    rate_diff: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    next_nsec: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    transport_state: struct_deserializer.deserialize_field()?,
                    cycle: struct_deserializer.deserialize_field()?,
                    xrun_duration: struct_deserializer.deserialize_field()?,
                });

                ignore_unknown_struct_fields(struct_deserializer)?;

                val
            }
        }

        deserializer.deserialize_struct(ClockVisitor)
    }
}

#[derive(Debug, Clone)]
pub struct NodeBlock {
    pub id: i32,
    pub name: String,
    pub prev_signal: i64,
    pub signal: i64,
    pub awake: i64,
    pub finish: i64,
    pub status: i32,
    pub latency: Fraction,
    pub xrun_count: Option<i32>, // Since https://gitlab.freedesktop.org/pipewire/pipewire/-/commit/2d253de359b080701601c491442373bf148bbbde
    pub pending: Option<i32>, // Since https://gitlab.freedesktop.org/pipewire/pipewire/-/commit/42806242a16ba42c5e3356799ffb9a1022578e73
    pub required: Option<i32>, // Since https://gitlab.freedesktop.org/pipewire/pipewire/-/commit/42806242a16ba42c5e3356799ffb9a1022578e73
}

impl<'de> PodDeserialize<'de> for NodeBlock {
    fn deserialize(
        deserializer: PodDeserializer<'de>,
    ) -> Result<(Self, DeserializeSuccess<'de>), DeserializeError<&'de [u8]>>
    where
        Self: Sized,
    {
        struct NodeBlockVisitor;

        impl<'de> Visitor<'de> for NodeBlockVisitor {
            type Value = NodeBlock;
            type ArrayElem = std::convert::Infallible;

            fn visit_struct(
                &self,
                struct_deserializer: &mut StructPodDeserializer<'de>,
            ) -> Result<Self::Value, DeserializeError<&'de [u8]>> {
                let val = Ok(NodeBlock {
                    id: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    name: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    prev_signal: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    signal: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    awake: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    finish: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    status: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    latency: struct_deserializer
                        .deserialize_field()?
                        .ok_or(DeserializeError::InvalidType)?,
                    xrun_count: struct_deserializer.deserialize_field()?,
                    pending: struct_deserializer.deserialize_field()?,
                    required: struct_deserializer.deserialize_field()?,
                });

                ignore_unknown_struct_fields(struct_deserializer)?;

                val
            }
        }

        deserializer.deserialize_struct(NodeBlockVisitor)
    }
}

#[derive(Debug)]
pub struct Profiling {
    pub info: Info,
    pub clock: Clock,
    pub driver: NodeBlock,
    pub followers: Vec<NodeBlock>,
}

impl<'de> PodDeserialize<'de> for Profiling {
    fn deserialize(
        deserializer: PodDeserializer<'de>,
    ) -> Result<(Self, DeserializeSuccess<'de>), DeserializeError<&'de [u8]>>
    where
        Self: Sized,
    {
        struct ProfilingVisitor;

        impl<'de> Visitor<'de> for ProfilingVisitor {
            type Value = Profiling;
            type ArrayElem = std::convert::Infallible;

            fn visit_object(
                &self,
                object_deserializer: &mut ObjectPodDeserializer<'de>,
            ) -> Result<Self::Value, DeserializeError<&'de [u8]>> {
                let info: Info = object_deserializer
                    .deserialize_property_key(spa::sys::SPA_PROFILER_info)?
                    .0;
                let clock: Clock = object_deserializer
                    .deserialize_property_key(spa::sys::SPA_PROFILER_clock)?
                    .0;
                let driver: NodeBlock = object_deserializer
                    .deserialize_property_key(spa::sys::SPA_PROFILER_driverBlock)?
                    .0;

                let mut followers = Vec::new();

                while let Some((v, key, _)) =
                    object_deserializer.deserialize_property::<spa::pod::Value>()?
                {
                    let spa::pod::Value::Struct(v) = v else {
                        continue;
                    };

                    let mut v = v.into_iter();

                    if key == spa::sys::SPA_PROFILER_followerBlock {
                        followers.push(NodeBlock {
                            id: v
                                .next()
                                .map_or(Err(DeserializeError::PropertyMissing), |v| {
                                    let spa::pod::Value::Int(v) = v else {
                                        return Err(DeserializeError::InvalidType);
                                    };
                                    Ok(v)
                                })?,
                            name: v
                                .next()
                                .map_or(Err(DeserializeError::PropertyMissing), |v| {
                                    let spa::pod::Value::String(v) = v else {
                                        return Err(DeserializeError::InvalidType);
                                    };
                                    Ok(v)
                                })?,
                            prev_signal: v.next().map_or(
                                Err(DeserializeError::PropertyMissing),
                                |v| {
                                    let spa::pod::Value::Long(v) = v else {
                                        return Err(DeserializeError::InvalidType);
                                    };
                                    Ok(v)
                                },
                            )?,
                            signal: v.next().map_or(
                                Err(DeserializeError::PropertyMissing),
                                |v| {
                                    let spa::pod::Value::Long(v) = v else {
                                        return Err(DeserializeError::InvalidType);
                                    };
                                    Ok(v)
                                },
                            )?,
                            awake: v.next().map_or(
                                Err(DeserializeError::PropertyMissing),
                                |v| {
                                    let spa::pod::Value::Long(v) = v else {
                                        return Err(DeserializeError::InvalidType);
                                    };
                                    Ok(v)
                                },
                            )?,
                            finish: v.next().map_or(
                                Err(DeserializeError::PropertyMissing),
                                |v| {
                                    let spa::pod::Value::Long(v) = v else {
                                        return Err(DeserializeError::InvalidType);
                                    };
                                    Ok(v)
                                },
                            )?,
                            status: v.next().map_or(
                                Err(DeserializeError::PropertyMissing),
                                |v| {
                                    let spa::pod::Value::Int(v) = v else {
                                        return Err(DeserializeError::InvalidType);
                                    };
                                    Ok(v)
                                },
                            )?,
                            latency: v.next().map_or(
                                Err(DeserializeError::PropertyMissing),
                                |v| {
                                    let spa::pod::Value::Fraction(v) = v else {
                                        return Err(DeserializeError::InvalidType);
                                    };
                                    Ok(v)
                                },
                            )?,
                            xrun_count: v.next().and_then(|v| {
                                let spa::pod::Value::Int(v) = v else {
                                    return None;
                                };
                                Some(v)
                            }),
                            pending: v.next().and_then(|v| {
                                let spa::pod::Value::Int(v) = v else {
                                    return None;
                                };
                                Some(v)
                            }),
                            required: v.next().and_then(|v| {
                                let spa::pod::Value::Int(v) = v else {
                                    return None;
                                };
                                Some(v)
                            }),
                        });
                    }
                }

                Ok(Profiling {
                    info,
                    clock,
                    driver,
                    followers,
                })
            }
        }

        deserializer.deserialize_object(ProfilingVisitor)
    }
}

#[derive(Debug)]
pub struct Profilings(pub Vec<Profiling>);

impl<'de> PodDeserialize<'de> for Profilings {
    fn deserialize(
        deserializer: PodDeserializer<'de>,
    ) -> Result<(Self, DeserializeSuccess<'de>), DeserializeError<&'de [u8]>>
    where
        Self: Sized,
    {
        struct ProfilerVisitor;

        impl<'de> Visitor<'de> for ProfilerVisitor {
            type Value = Profilings;
            type ArrayElem = std::convert::Infallible;

            fn visit_struct(
                &self,
                struct_deserializer: &mut StructPodDeserializer<'de>,
            ) -> Result<Self::Value, DeserializeError<&'de [u8]>> {
                let mut profilings = Vec::new();

                while let Some(p) = struct_deserializer.deserialize_field()? {
                    profilings.push(p);
                }

                Ok(Profilings(profilings))
            }
        }

        deserializer.deserialize_struct(ProfilerVisitor)
    }
}

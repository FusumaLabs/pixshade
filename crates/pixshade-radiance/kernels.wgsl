struct type_4 {
    member: u32,
    member_1: u32,
    member_2: u32,
    member_3: u32,
    member_4: f32,
    member_5: f32,
    member_6: u32,
    member_7: u32,
    member_8: u32,
    member_9: u32,
    member_10: f32,
    member_11: f32,
    member_12: f32,
    member_13: f32,
    member_14: u32,
    member_15: u32,
    member_16: u32,
    member_17: u32,
    member_18: f32,
    member_19: f32,
    member_20: u32,
    member_21: u32,
    member_22: f32,
    member_23: f32,
    member_24: f32,
    member_25: u32,
}

struct type_5 {
    member: type_4,
}

struct type_9 {
    member: array<vec4<f32>>,
}

struct type_12 {
    member: array<f32>,
}

struct type_21 {
    member: array<u32, 4>,
    member_1: array<f32, 4>,
}

struct type_23 {
    member: f32,
    member_1: f32,
    member_2: f32,
}

struct type_25 {
    member: type_23,
    member_1: f32,
}

var<private> global: vec3<u32>;
@group(0) @binding(0) 
var<storage> global_1: type_5;
@group(0) @binding(1) 
var<storage> global_2: type_9;
@group(0) @binding(2) 
var<storage> global_3: type_12;
@group(0) @binding(3) 
var<storage> global_4: type_9;
@group(0) @binding(4) 
var<storage, read_write> global_5: type_9;

fn function_() {
    var phi_4971_: bool;
    var phi_4986_: bool;
    var phi_5029_: bool;
    var phi_5044_: bool;
    var phi_371_: u32;
    var phi_374_: type_23;
    var phi_372_: u32;
    var phi_375_: type_23;
    var phi_8599_: bool;
    var local: type_23;
    var local_1: type_23;
    var local_2: type_23;
    var phi_8615_: bool;
    var phi_412_: type_23;
    var phi_544_: u32;
    var phi_547_: type_23;
    var phi_545_: u32;
    var phi_548_: type_23;
    var phi_8612_: bool;
    var local_3: type_23;
    var local_4: type_23;
    var local_5: type_23;
    var phi_8619_: bool;
    var phi_585_: type_23;
    var phi_718_: u32;
    var phi_721_: type_23;
    var phi_719_: u32;
    var phi_722_: type_23;
    var phi_8616_: bool;
    var local_6: type_23;
    var local_7: type_23;
    var local_8: type_23;
    var phi_8623_: bool;
    var phi_759_: type_23;
    var phi_892_: u32;
    var phi_895_: type_23;
    var phi_893_: u32;
    var phi_896_: type_23;
    var phi_8620_: bool;
    var local_9: type_23;
    var local_10: type_23;
    var local_11: type_23;
    var phi_933_: type_23;

    switch bitcast<i32>(0u) {
        default: {
            let _e62 = global;
            let _e65 = arrayLength((&global_4.member));
            let _e71 = global_1.member.member_3;
            let _e74 = ((_e62.y * _e71) + _e62.x);
            if (_e62.x < _e71) {
                let _e78 = global_1.member.member_2;
                if (_e74 < _e78) {
                    let _e82 = global_1.member.member;
                    let _e85 = global_1.member.member_16;
                    let _e88 = global_1.member.member_25;
                    let _e91 = global_1.member.member_4;
                    let _e94 = global_1.member.member_5;
                    let _e97 = global_1.member.member_6;
                    let _e100 = global_1.member.member_7;
                    let _e101 = (_e82 == 0u);
                    if _e101 {
                        break;
                    }
                    if _e101 {
                        break;
                    }
                    let _e108 = (_e97 - 1u);
                    let _e109 = f32(_e108);
                    let _e112 = ((((f32((_e74 % _e82)) + 0.5f) / _e91) - 0.5f) + _e94);
                    if (_e112 != _e112) {
                        phi_4971_ = true;
                    } else {
                        phi_4971_ = (0f >= _e112);
                    }
                    let _e116 = phi_4971_;
                    let _e117 = select(_e112, 0f, _e116);
                    if (_e117 != _e117) {
                        phi_4986_ = true;
                    } else {
                        phi_4986_ = (_e109 <= _e117);
                    }
                    let _e121 = phi_4986_;
                    let _e122 = select(_e117, _e109, _e121);
                    let _e123 = floor(_e122);
                    let _e128 = select(select(u32(_e123), 0u, (_e123 < 0f)), 4294967295u, (_e123 > 4294967000f));
                    let _e129 = (_e128 + 1u);
                    let _e131 = select(_e108, _e129, (_e129 < _e97));
                    let _e133 = (_e122 - f32(_e128));
                    let _e134 = (_e100 - 1u);
                    let _e135 = f32(_e134);
                    let _e138 = ((((f32((_e74 / _e82)) + 0.5f) / _e91) - 0.5f) + _e94);
                    if (_e138 != _e138) {
                        phi_5029_ = true;
                    } else {
                        phi_5029_ = (0f >= _e138);
                    }
                    let _e142 = phi_5029_;
                    let _e143 = select(_e138, 0f, _e142);
                    if (_e143 != _e143) {
                        phi_5044_ = true;
                    } else {
                        phi_5044_ = (_e135 <= _e143);
                    }
                    let _e147 = phi_5044_;
                    let _e148 = select(_e143, _e135, _e147);
                    let _e149 = floor(_e148);
                    let _e154 = select(select(u32(_e149), 0u, (_e149 < 0f)), 4294967295u, (_e149 > 4294967000f));
                    let _e155 = (_e154 + 1u);
                    let _e159 = (_e148 - f32(_e154));
                    let _e160 = (_e154 * _e97);
                    let _e161 = (_e160 + _e128);
                    let _e162 = (_e160 + _e131);
                    let _e163 = (select(_e134, _e155, (_e155 < _e100)) * _e97);
                    let _e164 = (_e163 + _e128);
                    let _e165 = (_e163 + _e131);
                    let _e166 = (1f - _e133);
                    let _e167 = (1f - _e159);
                    let _e168 = (_e166 * _e167);
                    let _e169 = (_e133 * _e167);
                    let _e170 = (_e166 * _e159);
                    let _e171 = (_e133 * _e159);
                    let _e172 = (_e88 == 0u);
                    if _e172 {
                        break;
                    }
                    let _e173 = (_e85 / _e88);
                    let _e174 = (_e173 == 0u);
                    if _e174 {
                        break;
                    }
                    if _e174 {
                        break;
                    }
                    let _e179 = (((_e161 / _e173) * _e85) + ((_e161 % _e173) * _e88));
                    let _e180 = (_e88 == 4u);
                    if _e180 {
                        if (_e179 < _e65) {
                        } else {
                            break;
                        }
                        let _e229 = global_4.member[_e179][0u];
                        let _e232 = global_4.member[_e179][1u];
                        let _e235 = global_4.member[_e179][2u];
                        let _e236 = (_e179 + 1u);
                        if (_e236 < _e65) {
                        } else {
                            break;
                        }
                        let _e240 = global_4.member[_e236][0u];
                        let _e243 = global_4.member[_e236][1u];
                        let _e246 = global_4.member[_e236][2u];
                        let _e250 = (_e179 + 2u);
                        if (_e250 < _e65) {
                        } else {
                            break;
                        }
                        let _e254 = global_4.member[_e250][0u];
                        let _e257 = global_4.member[_e250][1u];
                        let _e260 = global_4.member[_e250][2u];
                        let _e264 = (_e179 + 3u);
                        if (_e264 < _e65) {
                        } else {
                            break;
                        }
                        let _e268 = global_4.member[_e264][0u];
                        let _e271 = global_4.member[_e264][1u];
                        let _e274 = global_4.member[_e264][2u];
                        phi_8615_ = false;
                        phi_412_ = type_23(((((_e229 + _e240) + _e254) + _e268) * 0.25f), ((((_e232 + _e243) + _e257) + _e271) * 0.25f), ((((_e235 + _e246) + _e260) + _e274) * 0.25f));
                    } else {
                        phi_371_ = 0u;
                        phi_374_ = type_23(0f, 0f, 0f);
                        loop {
                            let _e182 = phi_371_;
                            let _e184 = phi_374_;
                            local = _e184;
                            local_1 = _e184;
                            local_2 = _e184;
                            let _e185 = (_e182 < _e88);
                            if _e185 {
                                let _e186 = (_e179 + _e182);
                                if (_e186 < _e65) {
                                } else {
                                    phi_8599_ = true;
                                    break;
                                }
                                let _e190 = global_4.member[_e186][0u];
                                let _e193 = global_4.member[_e186][1u];
                                let _e196 = global_4.member[_e186][2u];
                                phi_372_ = (_e182 + 1u);
                                phi_375_ = type_23((_e184.member + _e190), (_e184.member_1 + _e193), (_e184.member_2 + _e196));
                            } else {
                                phi_372_ = u32();
                                phi_375_ = type_23();
                            }
                            let _e206 = phi_372_;
                            let _e208 = phi_375_;
                            continue;
                            continuing {
                                phi_371_ = _e206;
                                phi_374_ = _e208;
                                phi_8599_ = false;
                                break if !(_e185);
                            }
                        }
                        let _e211 = phi_8599_;
                        if _e211 {
                            break;
                        }
                        let _e212 = f32(_e88);
                        let _e214 = local;
                        let _e218 = local_1;
                        let _e222 = local_2;
                        phi_8615_ = _e211;
                        phi_412_ = type_23((_e214.member / _e212), (_e218.member_1 / _e212), (_e222.member_2 / _e212));
                    }
                    let _e283 = phi_8615_;
                    let _e285 = phi_412_;
                    if _e172 {
                        break;
                    }
                    if _e174 {
                        break;
                    }
                    if _e174 {
                        break;
                    }
                    let _e296 = (((_e162 / _e173) * _e85) + ((_e162 % _e173) * _e88));
                    if _e180 {
                        if (_e296 < _e65) {
                        } else {
                            break;
                        }
                        let _e345 = global_4.member[_e296][0u];
                        let _e348 = global_4.member[_e296][1u];
                        let _e351 = global_4.member[_e296][2u];
                        let _e352 = (_e296 + 1u);
                        if (_e352 < _e65) {
                        } else {
                            break;
                        }
                        let _e356 = global_4.member[_e352][0u];
                        let _e359 = global_4.member[_e352][1u];
                        let _e362 = global_4.member[_e352][2u];
                        let _e366 = (_e296 + 2u);
                        if (_e366 < _e65) {
                        } else {
                            break;
                        }
                        let _e370 = global_4.member[_e366][0u];
                        let _e373 = global_4.member[_e366][1u];
                        let _e376 = global_4.member[_e366][2u];
                        let _e380 = (_e296 + 3u);
                        if (_e380 < _e65) {
                        } else {
                            break;
                        }
                        let _e384 = global_4.member[_e380][0u];
                        let _e387 = global_4.member[_e380][1u];
                        let _e390 = global_4.member[_e380][2u];
                        phi_8619_ = _e283;
                        phi_585_ = type_23(((((_e345 + _e356) + _e370) + _e384) * 0.25f), ((((_e348 + _e359) + _e373) + _e387) * 0.25f), ((((_e351 + _e362) + _e376) + _e390) * 0.25f));
                    } else {
                        phi_544_ = 0u;
                        phi_547_ = type_23(0f, 0f, 0f);
                        loop {
                            let _e298 = phi_544_;
                            let _e300 = phi_547_;
                            local_3 = _e300;
                            local_4 = _e300;
                            local_5 = _e300;
                            let _e301 = (_e298 < _e88);
                            if _e301 {
                                let _e302 = (_e296 + _e298);
                                if (_e302 < _e65) {
                                } else {
                                    phi_8612_ = true;
                                    break;
                                }
                                let _e306 = global_4.member[_e302][0u];
                                let _e309 = global_4.member[_e302][1u];
                                let _e312 = global_4.member[_e302][2u];
                                phi_545_ = (_e298 + 1u);
                                phi_548_ = type_23((_e300.member + _e306), (_e300.member_1 + _e309), (_e300.member_2 + _e312));
                            } else {
                                phi_545_ = u32();
                                phi_548_ = type_23();
                            }
                            let _e322 = phi_545_;
                            let _e324 = phi_548_;
                            continue;
                            continuing {
                                phi_544_ = _e322;
                                phi_547_ = _e324;
                                phi_8612_ = _e283;
                                break if !(_e301);
                            }
                        }
                        let _e327 = phi_8612_;
                        if _e327 {
                            break;
                        }
                        let _e328 = f32(_e88);
                        let _e330 = local_3;
                        let _e334 = local_4;
                        let _e338 = local_5;
                        phi_8619_ = _e327;
                        phi_585_ = type_23((_e330.member / _e328), (_e334.member_1 / _e328), (_e338.member_2 / _e328));
                    }
                    let _e399 = phi_8619_;
                    let _e401 = phi_585_;
                    if _e172 {
                        break;
                    }
                    if _e174 {
                        break;
                    }
                    if _e174 {
                        break;
                    }
                    let _e415 = (((_e164 / _e173) * _e85) + ((_e164 % _e173) * _e88));
                    if _e180 {
                        if (_e415 < _e65) {
                        } else {
                            break;
                        }
                        let _e464 = global_4.member[_e415][0u];
                        let _e467 = global_4.member[_e415][1u];
                        let _e470 = global_4.member[_e415][2u];
                        let _e471 = (_e415 + 1u);
                        if (_e471 < _e65) {
                        } else {
                            break;
                        }
                        let _e475 = global_4.member[_e471][0u];
                        let _e478 = global_4.member[_e471][1u];
                        let _e481 = global_4.member[_e471][2u];
                        let _e485 = (_e415 + 2u);
                        if (_e485 < _e65) {
                        } else {
                            break;
                        }
                        let _e489 = global_4.member[_e485][0u];
                        let _e492 = global_4.member[_e485][1u];
                        let _e495 = global_4.member[_e485][2u];
                        let _e499 = (_e415 + 3u);
                        if (_e499 < _e65) {
                        } else {
                            break;
                        }
                        let _e503 = global_4.member[_e499][0u];
                        let _e506 = global_4.member[_e499][1u];
                        let _e509 = global_4.member[_e499][2u];
                        phi_8623_ = _e399;
                        phi_759_ = type_23(((((_e464 + _e475) + _e489) + _e503) * 0.25f), ((((_e467 + _e478) + _e492) + _e506) * 0.25f), ((((_e470 + _e481) + _e495) + _e509) * 0.25f));
                    } else {
                        phi_718_ = 0u;
                        phi_721_ = type_23(0f, 0f, 0f);
                        loop {
                            let _e417 = phi_718_;
                            let _e419 = phi_721_;
                            local_6 = _e419;
                            local_7 = _e419;
                            local_8 = _e419;
                            let _e420 = (_e417 < _e88);
                            if _e420 {
                                let _e421 = (_e415 + _e417);
                                if (_e421 < _e65) {
                                } else {
                                    phi_8616_ = true;
                                    break;
                                }
                                let _e425 = global_4.member[_e421][0u];
                                let _e428 = global_4.member[_e421][1u];
                                let _e431 = global_4.member[_e421][2u];
                                phi_719_ = (_e417 + 1u);
                                phi_722_ = type_23((_e419.member + _e425), (_e419.member_1 + _e428), (_e419.member_2 + _e431));
                            } else {
                                phi_719_ = u32();
                                phi_722_ = type_23();
                            }
                            let _e441 = phi_719_;
                            let _e443 = phi_722_;
                            continue;
                            continuing {
                                phi_718_ = _e441;
                                phi_721_ = _e443;
                                phi_8616_ = _e399;
                                break if !(_e420);
                            }
                        }
                        let _e446 = phi_8616_;
                        if _e446 {
                            break;
                        }
                        let _e447 = f32(_e88);
                        let _e449 = local_6;
                        let _e453 = local_7;
                        let _e457 = local_8;
                        phi_8623_ = _e446;
                        phi_759_ = type_23((_e449.member / _e447), (_e453.member_1 / _e447), (_e457.member_2 / _e447));
                    }
                    let _e518 = phi_8623_;
                    let _e520 = phi_759_;
                    if _e172 {
                        break;
                    }
                    if _e174 {
                        break;
                    }
                    if _e174 {
                        break;
                    }
                    let _e534 = (((_e165 / _e173) * _e85) + ((_e165 % _e173) * _e88));
                    if _e180 {
                        if (_e534 < _e65) {
                        } else {
                            break;
                        }
                        let _e583 = global_4.member[_e534][0u];
                        let _e586 = global_4.member[_e534][1u];
                        let _e589 = global_4.member[_e534][2u];
                        let _e590 = (_e534 + 1u);
                        if (_e590 < _e65) {
                        } else {
                            break;
                        }
                        let _e594 = global_4.member[_e590][0u];
                        let _e597 = global_4.member[_e590][1u];
                        let _e600 = global_4.member[_e590][2u];
                        let _e604 = (_e534 + 2u);
                        if (_e604 < _e65) {
                        } else {
                            break;
                        }
                        let _e608 = global_4.member[_e604][0u];
                        let _e611 = global_4.member[_e604][1u];
                        let _e614 = global_4.member[_e604][2u];
                        let _e618 = (_e534 + 3u);
                        if (_e618 < _e65) {
                        } else {
                            break;
                        }
                        let _e622 = global_4.member[_e618][0u];
                        let _e625 = global_4.member[_e618][1u];
                        let _e628 = global_4.member[_e618][2u];
                        phi_933_ = type_23(((((_e583 + _e594) + _e608) + _e622) * 0.25f), ((((_e586 + _e597) + _e611) + _e625) * 0.25f), ((((_e589 + _e600) + _e614) + _e628) * 0.25f));
                    } else {
                        phi_892_ = 0u;
                        phi_895_ = type_23(0f, 0f, 0f);
                        loop {
                            let _e536 = phi_892_;
                            let _e538 = phi_895_;
                            local_9 = _e538;
                            local_10 = _e538;
                            local_11 = _e538;
                            let _e539 = (_e536 < _e88);
                            if _e539 {
                                let _e540 = (_e534 + _e536);
                                if (_e540 < _e65) {
                                } else {
                                    phi_8620_ = true;
                                    break;
                                }
                                let _e544 = global_4.member[_e540][0u];
                                let _e547 = global_4.member[_e540][1u];
                                let _e550 = global_4.member[_e540][2u];
                                phi_893_ = (_e536 + 1u);
                                phi_896_ = type_23((_e538.member + _e544), (_e538.member_1 + _e547), (_e538.member_2 + _e550));
                            } else {
                                phi_893_ = u32();
                                phi_896_ = type_23();
                            }
                            let _e560 = phi_893_;
                            let _e562 = phi_896_;
                            continue;
                            continuing {
                                phi_892_ = _e560;
                                phi_895_ = _e562;
                                phi_8620_ = _e518;
                                break if !(_e539);
                            }
                        }
                        let _e565 = phi_8620_;
                        if _e565 {
                            break;
                        }
                        let _e566 = f32(_e88);
                        let _e568 = local_9;
                        let _e572 = local_10;
                        let _e576 = local_11;
                        phi_933_ = type_23((_e568.member / _e566), (_e572.member_1 / _e566), (_e576.member_2 / _e566));
                    }
                    let _e637 = phi_933_;
                    if (_e74 < arrayLength((&global_5.member))) {
                    } else {
                        break;
                    }
                    global_5.member[_e74] = vec4<f32>(((((_e285.member * _e168) + (_e401.member * _e169)) + (_e520.member * _e170)) + (_e637.member * _e171)), ((((_e285.member_1 * _e168) + (_e401.member_1 * _e169)) + (_e520.member_1 * _e170)) + (_e637.member_1 * _e171)), ((((_e285.member_2 * _e168) + (_e401.member_2 * _e169)) + (_e520.member_2 * _e170)) + (_e637.member_2 * _e171)), 1f);
                }
            }
            break;
        }
    }
    return;
}

fn function_1() {
    var phi_5499_: bool;
    var phi_5514_: bool;
    var phi_5557_: bool;
    var phi_5572_: bool;
    var phi_1249_: f32;
    var phi_1250_: type_21;
    var phi_1251_: f32;
    var phi_1299_: f32;
    var phi_1301_: f32;
    var phi_1302_: bool;
    var phi_1303_: f32;
    var phi_1304_: bool;
    var phi_1305_: f32;
    var phi_1306_: bool;
    var phi_8284_: bool;
    var phi_8314_: bool;
    var phi_8329_: bool;
    var phi_8256_: bool;
    var phi_8638_: f32;
    var phi_8628_: f32;
    var phi_8273_: bool;
    var phi_8371_: bool;
    var phi_8386_: bool;
    var phi_8401_: bool;
    var phi_8416_: bool;
    var phi_8343_: bool;
    var phi_8646_: f32;
    var phi_8640_: f32;
    var phi_8360_: bool;
    var phi_8232_: bool;
    var phi_8652_: f32;
    var phi_8649_: f32;
    var phi_8236_: bool;
    var phi_8237_: bool;
    var phi_4467_: i32;
    var phi_4470_: i32;
    var phi_4472_: u32;
    var phi_4474_: bool;
    var phi_4476_: f32;
    var phi_4478_: bool;
    var phi_4480_: f32;
    var phi_4482_: type_23;
    var phi_8431_: bool;
    var phi_4545_: i32;
    var phi_4546_: i32;
    var phi_8452_: f32;
    var phi_8454_: f32;
    var phi_8471_: f32;
    var phi_8473_: f32;
    var phi_8484_: bool;
    var phi_8499_: bool;
    var phi_4635_: bool;
    var phi_4636_: f32;
    var phi_4637_: type_23;
    var phi_4638_: bool;
    var phi_4639_: f32;
    var phi_4640_: type_23;
    var phi_8538_: bool;
    var phi_4657_: i32;
    var phi_4668_: i32;
    var phi_4685_: bool;
    var phi_4686_: bool;
    var phi_4687_: bool;
    var phi_4692_: i32;
    var phi_4693_: i32;
    var phi_4695_: f32;
    var phi_4696_: bool;
    var phi_4697_: f32;
    var phi_4698_: type_23;
    var phi_4699_: i32;
    var phi_4700_: i32;
    var phi_4701_: u32;
    var phi_4702_: bool;
    var phi_4703_: f32;
    var phi_4704_: bool;
    var phi_4705_: f32;
    var phi_4706_: type_23;
    var phi_4468_: i32;
    var phi_4471_: i32;
    var phi_4473_: u32;
    var phi_4475_: bool;
    var phi_4477_: f32;
    var phi_4479_: bool;
    var phi_4481_: f32;
    var phi_4483_: type_23;
    var phi_4707_: bool;
    var phi_8654_: bool;
    var local_12: type_23;
    var local_13: f32;
    var phi_4709_: type_25;
    var phi_7528_: bool;
    var phi_7558_: bool;
    var phi_7573_: bool;
    var phi_7500_: bool;
    var phi_8743_: f32;
    var phi_8733_: f32;
    var phi_7517_: bool;
    var phi_7615_: bool;
    var phi_7630_: bool;
    var phi_7645_: bool;
    var phi_7660_: bool;
    var phi_7587_: bool;
    var phi_8751_: f32;
    var phi_8745_: f32;
    var phi_7604_: bool;
    var phi_7476_: bool;
    var phi_8757_: f32;
    var phi_8754_: f32;
    var phi_7480_: bool;
    var phi_7481_: bool;
    var phi_3435_: i32;
    var phi_3438_: i32;
    var phi_3440_: u32;
    var phi_3442_: bool;
    var phi_3444_: f32;
    var phi_3446_: bool;
    var phi_3448_: f32;
    var phi_3450_: type_23;
    var phi_7675_: bool;
    var phi_3513_: i32;
    var phi_3514_: i32;
    var phi_7696_: f32;
    var phi_7698_: f32;
    var phi_7715_: f32;
    var phi_7717_: f32;
    var phi_7728_: bool;
    var phi_7743_: bool;
    var phi_3603_: bool;
    var phi_3604_: f32;
    var phi_3605_: type_23;
    var phi_3606_: bool;
    var phi_3607_: f32;
    var phi_3608_: type_23;
    var phi_7782_: bool;
    var phi_3625_: i32;
    var phi_3636_: i32;
    var phi_3653_: bool;
    var phi_3654_: bool;
    var phi_3655_: bool;
    var phi_3660_: i32;
    var phi_3661_: i32;
    var phi_3663_: f32;
    var phi_3664_: bool;
    var phi_3665_: f32;
    var phi_3666_: type_23;
    var phi_3667_: i32;
    var phi_3668_: i32;
    var phi_3669_: u32;
    var phi_3670_: bool;
    var phi_3671_: f32;
    var phi_3672_: bool;
    var phi_3673_: f32;
    var phi_3674_: type_23;
    var phi_3436_: i32;
    var phi_3439_: i32;
    var phi_3441_: u32;
    var phi_3443_: bool;
    var phi_3445_: f32;
    var phi_3447_: bool;
    var phi_3449_: f32;
    var phi_3451_: type_23;
    var phi_3675_: bool;
    var phi_8759_: bool;
    var local_14: type_23;
    var local_15: f32;
    var phi_8820_: bool;
    var phi_3677_: type_25;
    var phi_3821_: u32;
    var phi_3824_: type_23;
    var phi_3822_: u32;
    var phi_3825_: type_23;
    var phi_8817_: bool;
    var local_16: type_23;
    var local_17: type_23;
    var local_18: type_23;
    var phi_8824_: bool;
    var phi_3862_: type_23;
    var phi_4009_: u32;
    var phi_4012_: type_23;
    var phi_4010_: u32;
    var phi_4013_: type_23;
    var phi_8821_: bool;
    var local_19: type_23;
    var local_20: type_23;
    var local_21: type_23;
    var phi_8828_: bool;
    var phi_4050_: type_23;
    var phi_4198_: u32;
    var phi_4201_: type_23;
    var phi_4199_: u32;
    var phi_4202_: type_23;
    var phi_8825_: bool;
    var local_22: type_23;
    var local_23: type_23;
    var local_24: type_23;
    var phi_8832_: bool;
    var phi_4239_: type_23;
    var phi_4387_: u32;
    var phi_4390_: type_23;
    var phi_4388_: u32;
    var phi_4391_: type_23;
    var phi_8829_: bool;
    var local_25: type_23;
    var local_26: type_23;
    var local_27: type_23;
    var phi_4428_: type_23;
    var phi_4441_: type_23;
    var phi_1503_: u32;
    var phi_1506_: type_23;
    var phi_1504_: u32;
    var phi_1507_: type_23;
    var phi_8833_: bool;
    var local_28: type_23;
    var local_29: type_23;
    var local_30: type_23;
    var phi_8886_: bool;
    var phi_1544_: type_23;
    var phi_5764_: bool;
    var phi_5794_: bool;
    var phi_5809_: bool;
    var phi_5736_: bool;
    var phi_8850_: f32;
    var phi_8840_: f32;
    var phi_5753_: bool;
    var phi_5851_: bool;
    var phi_5866_: bool;
    var phi_5881_: bool;
    var phi_5896_: bool;
    var phi_5823_: bool;
    var phi_8858_: f32;
    var phi_8852_: f32;
    var phi_5840_: bool;
    var phi_5712_: bool;
    var phi_8864_: f32;
    var phi_8861_: f32;
    var phi_5716_: bool;
    var phi_5717_: bool;
    var phi_1603_: i32;
    var phi_1606_: i32;
    var phi_1608_: u32;
    var phi_1610_: bool;
    var phi_1612_: f32;
    var phi_1614_: bool;
    var phi_1616_: f32;
    var phi_1618_: type_23;
    var phi_5911_: bool;
    var phi_1681_: i32;
    var phi_1682_: i32;
    var phi_5932_: f32;
    var phi_5934_: f32;
    var phi_5951_: f32;
    var phi_5953_: f32;
    var phi_5964_: bool;
    var phi_5979_: bool;
    var phi_1771_: bool;
    var phi_1772_: f32;
    var phi_1773_: type_23;
    var phi_1774_: bool;
    var phi_1775_: f32;
    var phi_1776_: type_23;
    var phi_6018_: bool;
    var phi_1793_: i32;
    var phi_1804_: i32;
    var phi_1821_: bool;
    var phi_1822_: bool;
    var phi_1823_: bool;
    var phi_1828_: i32;
    var phi_1829_: i32;
    var phi_1831_: f32;
    var phi_1832_: bool;
    var phi_1833_: f32;
    var phi_1834_: type_23;
    var phi_1835_: i32;
    var phi_1836_: i32;
    var phi_1837_: u32;
    var phi_1838_: bool;
    var phi_1839_: f32;
    var phi_1840_: bool;
    var phi_1841_: f32;
    var phi_1842_: type_23;
    var phi_1604_: i32;
    var phi_1607_: i32;
    var phi_1609_: u32;
    var phi_1611_: bool;
    var phi_1613_: f32;
    var phi_1615_: bool;
    var phi_1617_: f32;
    var phi_1619_: type_23;
    var phi_1843_: bool;
    var phi_8866_: bool;
    var local_31: type_23;
    var local_32: f32;
    var phi_8933_: bool;
    var phi_1845_: type_25;
    var phi_8932_: bool;
    var phi_1847_: type_25;
    var phi_1848_: bool;
    var phi_1853_: type_25;
    var phi_8930_: bool;
    var phi_1859_: type_23;
    var phi_1860_: type_23;
    var phi_8929_: bool;
    var phi_1861_: type_23;
    var phi_1862_: type_23;
    var phi_1867_: type_23;
    var phi_2017_: u32;
    var phi_2020_: type_23;
    var phi_2018_: u32;
    var phi_2021_: type_23;
    var phi_8925_: bool;
    var local_33: type_23;
    var local_34: type_23;
    var local_35: type_23;
    var phi_8984_: bool;
    var phi_2058_: type_23;
    var phi_6221_: bool;
    var phi_6251_: bool;
    var phi_6266_: bool;
    var phi_6193_: bool;
    var phi_8948_: f32;
    var phi_8938_: f32;
    var phi_6210_: bool;
    var phi_6308_: bool;
    var phi_6323_: bool;
    var phi_6338_: bool;
    var phi_6353_: bool;
    var phi_6280_: bool;
    var phi_8956_: f32;
    var phi_8950_: f32;
    var phi_6297_: bool;
    var phi_6169_: bool;
    var phi_8962_: f32;
    var phi_8959_: f32;
    var phi_6173_: bool;
    var phi_6174_: bool;
    var phi_2117_: i32;
    var phi_2120_: i32;
    var phi_2122_: u32;
    var phi_2124_: bool;
    var phi_2126_: f32;
    var phi_2128_: bool;
    var phi_2130_: f32;
    var phi_2132_: type_23;
    var phi_6368_: bool;
    var phi_2195_: i32;
    var phi_2196_: i32;
    var phi_6389_: f32;
    var phi_6391_: f32;
    var phi_6408_: f32;
    var phi_6410_: f32;
    var phi_6421_: bool;
    var phi_6436_: bool;
    var phi_2285_: bool;
    var phi_2286_: f32;
    var phi_2287_: type_23;
    var phi_2288_: bool;
    var phi_2289_: f32;
    var phi_2290_: type_23;
    var phi_6475_: bool;
    var phi_2307_: i32;
    var phi_2318_: i32;
    var phi_2335_: bool;
    var phi_2336_: bool;
    var phi_2337_: bool;
    var phi_2342_: i32;
    var phi_2343_: i32;
    var phi_2345_: f32;
    var phi_2346_: bool;
    var phi_2347_: f32;
    var phi_2348_: type_23;
    var phi_2349_: i32;
    var phi_2350_: i32;
    var phi_2351_: u32;
    var phi_2352_: bool;
    var phi_2353_: f32;
    var phi_2354_: bool;
    var phi_2355_: f32;
    var phi_2356_: type_23;
    var phi_2118_: i32;
    var phi_2121_: i32;
    var phi_2123_: u32;
    var phi_2125_: bool;
    var phi_2127_: f32;
    var phi_2129_: bool;
    var phi_2131_: f32;
    var phi_2133_: type_23;
    var phi_2357_: bool;
    var phi_8964_: bool;
    var local_36: type_23;
    var local_37: f32;
    var phi_9031_: bool;
    var phi_2359_: type_25;
    var phi_9030_: bool;
    var phi_2361_: type_25;
    var phi_2362_: bool;
    var phi_2367_: type_25;
    var phi_9028_: bool;
    var phi_2373_: type_23;
    var phi_2374_: type_23;
    var phi_9027_: bool;
    var phi_2375_: type_23;
    var phi_2376_: type_23;
    var phi_2381_: type_23;
    var phi_2532_: u32;
    var phi_2535_: type_23;
    var phi_2533_: u32;
    var phi_2536_: type_23;
    var phi_9023_: bool;
    var local_38: type_23;
    var local_39: type_23;
    var local_40: type_23;
    var phi_9082_: bool;
    var phi_2573_: type_23;
    var phi_6690_: bool;
    var phi_6720_: bool;
    var phi_6735_: bool;
    var phi_6662_: bool;
    var phi_9046_: f32;
    var phi_9036_: f32;
    var phi_6679_: bool;
    var phi_6777_: bool;
    var phi_6792_: bool;
    var phi_6807_: bool;
    var phi_6822_: bool;
    var phi_6749_: bool;
    var phi_9054_: f32;
    var phi_9048_: f32;
    var phi_6766_: bool;
    var phi_6638_: bool;
    var phi_9060_: f32;
    var phi_9057_: f32;
    var phi_6642_: bool;
    var phi_6643_: bool;
    var phi_2632_: i32;
    var phi_2635_: i32;
    var phi_2637_: u32;
    var phi_2639_: bool;
    var phi_2641_: f32;
    var phi_2643_: bool;
    var phi_2645_: f32;
    var phi_2647_: type_23;
    var phi_6837_: bool;
    var phi_2710_: i32;
    var phi_2711_: i32;
    var phi_6858_: f32;
    var phi_6860_: f32;
    var phi_6877_: f32;
    var phi_6879_: f32;
    var phi_6890_: bool;
    var phi_6905_: bool;
    var phi_2800_: bool;
    var phi_2801_: f32;
    var phi_2802_: type_23;
    var phi_2803_: bool;
    var phi_2804_: f32;
    var phi_2805_: type_23;
    var phi_6944_: bool;
    var phi_2822_: i32;
    var phi_2833_: i32;
    var phi_2850_: bool;
    var phi_2851_: bool;
    var phi_2852_: bool;
    var phi_2857_: i32;
    var phi_2858_: i32;
    var phi_2860_: f32;
    var phi_2861_: bool;
    var phi_2862_: f32;
    var phi_2863_: type_23;
    var phi_2864_: i32;
    var phi_2865_: i32;
    var phi_2866_: u32;
    var phi_2867_: bool;
    var phi_2868_: f32;
    var phi_2869_: bool;
    var phi_2870_: f32;
    var phi_2871_: type_23;
    var phi_2633_: i32;
    var phi_2636_: i32;
    var phi_2638_: u32;
    var phi_2640_: bool;
    var phi_2642_: f32;
    var phi_2644_: bool;
    var phi_2646_: f32;
    var phi_2648_: type_23;
    var phi_2872_: bool;
    var phi_9062_: bool;
    var local_41: type_23;
    var local_42: f32;
    var phi_9129_: bool;
    var phi_2874_: type_25;
    var phi_9128_: bool;
    var phi_2876_: type_25;
    var phi_2877_: bool;
    var phi_2882_: type_25;
    var phi_9126_: bool;
    var phi_2888_: type_23;
    var phi_2889_: type_23;
    var phi_9125_: bool;
    var phi_2890_: type_23;
    var phi_2891_: type_23;
    var phi_2896_: type_23;
    var phi_3047_: u32;
    var phi_3050_: type_23;
    var phi_3048_: u32;
    var phi_3051_: type_23;
    var phi_9121_: bool;
    var local_43: type_23;
    var local_44: type_23;
    var local_45: type_23;
    var phi_9180_: bool;
    var phi_3088_: type_23;
    var phi_7159_: bool;
    var phi_7189_: bool;
    var phi_7204_: bool;
    var phi_7131_: bool;
    var phi_9144_: f32;
    var phi_9134_: f32;
    var phi_7148_: bool;
    var phi_7246_: bool;
    var phi_7261_: bool;
    var phi_7276_: bool;
    var phi_7291_: bool;
    var phi_7218_: bool;
    var phi_9152_: f32;
    var phi_9146_: f32;
    var phi_7235_: bool;
    var phi_7107_: bool;
    var phi_9158_: f32;
    var phi_9155_: f32;
    var phi_7111_: bool;
    var phi_7112_: bool;
    var phi_3147_: i32;
    var phi_3150_: i32;
    var phi_3152_: u32;
    var phi_3154_: bool;
    var phi_3156_: f32;
    var phi_3158_: bool;
    var phi_3160_: f32;
    var phi_3162_: type_23;
    var phi_7306_: bool;
    var phi_3225_: i32;
    var phi_3226_: i32;
    var phi_7327_: f32;
    var phi_7329_: f32;
    var phi_7346_: f32;
    var phi_7348_: f32;
    var phi_7359_: bool;
    var phi_7374_: bool;
    var phi_3315_: bool;
    var phi_3316_: f32;
    var phi_3317_: type_23;
    var phi_3318_: bool;
    var phi_3319_: f32;
    var phi_3320_: type_23;
    var phi_7413_: bool;
    var phi_3337_: i32;
    var phi_3348_: i32;
    var phi_3365_: bool;
    var phi_3366_: bool;
    var phi_3367_: bool;
    var phi_3372_: i32;
    var phi_3373_: i32;
    var phi_3375_: f32;
    var phi_3376_: bool;
    var phi_3377_: f32;
    var phi_3378_: type_23;
    var phi_3379_: i32;
    var phi_3380_: i32;
    var phi_3381_: u32;
    var phi_3382_: bool;
    var phi_3383_: f32;
    var phi_3384_: bool;
    var phi_3385_: f32;
    var phi_3386_: type_23;
    var phi_3148_: i32;
    var phi_3151_: i32;
    var phi_3153_: u32;
    var phi_3155_: bool;
    var phi_3157_: f32;
    var phi_3159_: bool;
    var phi_3161_: f32;
    var phi_3163_: type_23;
    var phi_3387_: bool;
    var phi_9160_: bool;
    var local_46: type_23;
    var local_47: f32;
    var phi_3389_: type_25;
    var phi_3391_: type_25;
    var phi_3392_: bool;
    var phi_3397_: type_25;
    var phi_3403_: type_23;
    var phi_3404_: type_23;
    var phi_3405_: type_23;
    var phi_3406_: type_23;
    var phi_3411_: type_23;
    var phi_4442_: type_23;
    var phi_4443_: type_23;
    var phi_4714_: type_23;
    var phi_4715_: type_23;
    var phi_4716_: bool;
    var phi_4720_: type_23;

    switch bitcast<i32>(0u) {
        default: {
            let _e62 = global;
            let _e65 = arrayLength((&global_2.member));
            let _e68 = arrayLength((&global_3.member));
            let _e71 = arrayLength((&global_4.member));
            let _e77 = global_1.member.member_3;
            let _e80 = ((_e62.y * _e77) + _e62.x);
            if (_e62.x < _e77) {
                let _e84 = global_1.member.member_2;
                if (_e80 < _e84) {
                    let _e88 = global_1.member.member;
                    let _e91 = global_1.member.member_1;
                    let _e94 = global_1.member.member_8;
                    let _e97 = global_1.member.member_16;
                    let _e100 = global_1.member.member_25;
                    let _e103 = global_1.member.member_4;
                    let _e106 = global_1.member.member_5;
                    let _e109 = global_1.member.member_6;
                    let _e112 = global_1.member.member_10;
                    let _e115 = global_1.member.member_11;
                    let _e118 = global_1.member.member_12;
                    let _e121 = global_1.member.member_13;
                    let _e124 = global_1.member.member_14;
                    let _e127 = global_1.member.member_15;
                    let _e130 = global_1.member.member_17;
                    let _e133 = global_1.member.member_20;
                    let _e134 = (_e133 != 0u);
                    let _e137 = global_1.member.member_21;
                    let _e138 = (_e137 != 0u);
                    let _e141 = global_1.member.member_22;
                    let _e144 = global_1.member.member_23;
                    let _e147 = global_1.member.member_24;
                    let _e148 = (_e94 == 0u);
                    if _e148 {
                        break;
                    }
                    let _e149 = (_e80 / _e94);
                    let _e150 = (_e109 == 0u);
                    if _e150 {
                        break;
                    }
                    if _e150 {
                        break;
                    }
                    let _e156 = (((f32((_e149 % _e109)) + 0.5f) - _e106) * _e103);
                    let _e160 = (((f32((_e149 / _e109)) + 0.5f) - _e106) * _e103);
                    if _e134 {
                        let _e161 = (_e124 - 1u);
                        let _e162 = f32(_e161);
                        let _e165 = (((_e156 / _e118) - 0.5f) + _e121);
                        if (_e165 != _e165) {
                            phi_5499_ = true;
                        } else {
                            phi_5499_ = (0f >= _e165);
                        }
                        let _e169 = phi_5499_;
                        let _e170 = select(_e165, 0f, _e169);
                        if (_e170 != _e170) {
                            phi_5514_ = true;
                        } else {
                            phi_5514_ = (_e162 <= _e170);
                        }
                        let _e174 = phi_5514_;
                        let _e175 = select(_e170, _e162, _e174);
                        let _e176 = floor(_e175);
                        let _e181 = select(select(u32(_e176), 0u, (_e176 < 0f)), 4294967295u, (_e176 > 4294967000f));
                        let _e182 = (_e181 + 1u);
                        let _e184 = select(_e161, _e182, (_e182 < _e124));
                        let _e186 = (_e175 - f32(_e181));
                        let _e187 = (_e127 - 1u);
                        let _e188 = f32(_e187);
                        let _e191 = (((_e160 / _e118) - 0.5f) + _e121);
                        if (_e191 != _e191) {
                            phi_5557_ = true;
                        } else {
                            phi_5557_ = (0f >= _e191);
                        }
                        let _e195 = phi_5557_;
                        let _e196 = select(_e191, 0f, _e195);
                        if (_e196 != _e196) {
                            phi_5572_ = true;
                        } else {
                            phi_5572_ = (_e188 <= _e196);
                        }
                        let _e200 = phi_5572_;
                        let _e201 = select(_e196, _e188, _e200);
                        let _e202 = floor(_e201);
                        let _e207 = select(select(u32(_e202), 0u, (_e202 < 0f)), 4294967295u, (_e202 > 4294967000f));
                        let _e208 = (_e207 + 1u);
                        let _e212 = (_e201 - f32(_e207));
                        let _e213 = (_e207 * _e124);
                        let _e216 = (select(_e187, _e208, (_e208 < _e127)) * _e124);
                        let _e220 = (1f - _e186);
                        let _e221 = (1f - _e212);
                        if _e138 {
                            phi_1249_ = (_e115 + (_e118 * 1.5f));
                        } else {
                            phi_1249_ = _e115;
                        }
                        let _e231 = phi_1249_;
                        phi_1250_ = type_21(array<u32, 4>((_e213 + _e181), (_e213 + _e184), (_e216 + _e181), (_e216 + _e184)), array<f32, 4>((_e220 * _e221), (_e186 * _e221), (_e220 * _e212), (_e186 * _e212)));
                        phi_1251_ = _e231;
                    } else {
                        phi_1250_ = type_21(array<u32, 4>(0u, 0u, 0u, 0u), array<f32, 4>(0f, 0f, 0f, 0f));
                        phi_1251_ = _e115;
                    }
                    let _e233 = phi_1250_;
                    let _e235 = phi_1251_;
                    if (_e156 >= 0f) {
                        if (_e160 >= 0f) {
                            if (_e156 < f32(_e88)) {
                                let _e241 = (_e160 < f32(_e91));
                                if _e241 {
                                    let _e253 = ((select(select(u32(_e160), 0u, (_e160 < 0f)), 4294967295u, (_e160 > 4294967000f)) * _e88) + select(select(u32(_e156), 0u, (_e156 < 0f)), 4294967295u, (_e156 > 4294967000f)));
                                    if (_e253 < _e68) {
                                    } else {
                                        break;
                                    }
                                    let _e256 = global_3.member[_e253];
                                    phi_1299_ = ((_e256 * 0.92f) - 1.5f);
                                } else {
                                    phi_1299_ = f32();
                                }
                                let _e260 = phi_1299_;
                                phi_1301_ = _e260;
                                phi_1302_ = select(true, false, _e241);
                            } else {
                                phi_1301_ = f32();
                                phi_1302_ = true;
                            }
                            let _e263 = phi_1301_;
                            let _e265 = phi_1302_;
                            phi_1303_ = _e263;
                            phi_1304_ = _e265;
                        } else {
                            phi_1303_ = f32();
                            phi_1304_ = true;
                        }
                        let _e267 = phi_1303_;
                        let _e269 = phi_1304_;
                        phi_1305_ = _e267;
                        phi_1306_ = _e269;
                    } else {
                        phi_1305_ = f32();
                        phi_1306_ = true;
                    }
                    let _e271 = phi_1305_;
                    let _e273 = phi_1306_;
                    let _e275 = (select(_e271, 0f, _e273) >= _e235);
                    if _e148 {
                        break;
                    }
                    let _e286 = (_e80 % _e94);
                    let _e291 = ((6.2831855f * (f32(_e286) + 0.5f)) / f32(_e94));
                    let _e292 = cos(_e291);
                    let _e293 = sin(_e291);
                    let _e295 = (_e156 + (_e292 * _e112));
                    let _e297 = (_e160 + (_e293 * _e112));
                    if _e134 {
                        if (_e130 == 0u) {
                            break;
                        }
                        let _e641 = (_e97 / _e130);
                        if _e138 {
                            let _e1472 = (_e233.member_1[0] <= 0f);
                            if _e1472 {
                                phi_8929_ = false;
                                phi_1861_ = type_23(0f, 0f, 0f);
                                phi_1862_ = type_23();
                            } else {
                                let _e1474 = ((_e233.member[0] * _e641) + _e286);
                                if (_e100 == 0u) {
                                    break;
                                }
                                let _e1476 = (_e97 / _e100);
                                let _e1477 = (_e1476 == 0u);
                                if _e1477 {
                                    break;
                                }
                                if _e1477 {
                                    break;
                                }
                                let _e1482 = (((_e1474 / _e1476) * _e97) + ((_e1474 % _e1476) * _e100));
                                if (_e100 == 4u) {
                                    if (_e1482 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1532 = global_4.member[_e1482][0u];
                                    let _e1535 = global_4.member[_e1482][1u];
                                    let _e1538 = global_4.member[_e1482][2u];
                                    let _e1539 = (_e1482 + 1u);
                                    if (_e1539 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1543 = global_4.member[_e1539][0u];
                                    let _e1546 = global_4.member[_e1539][1u];
                                    let _e1549 = global_4.member[_e1539][2u];
                                    let _e1553 = (_e1482 + 2u);
                                    if (_e1553 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1557 = global_4.member[_e1553][0u];
                                    let _e1560 = global_4.member[_e1553][1u];
                                    let _e1563 = global_4.member[_e1553][2u];
                                    let _e1567 = (_e1482 + 3u);
                                    if (_e1567 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1571 = global_4.member[_e1567][0u];
                                    let _e1574 = global_4.member[_e1567][1u];
                                    let _e1577 = global_4.member[_e1567][2u];
                                    phi_8886_ = false;
                                    phi_1544_ = type_23(((((_e1532 + _e1543) + _e1557) + _e1571) * 0.25f), ((((_e1535 + _e1546) + _e1560) + _e1574) * 0.25f), ((((_e1538 + _e1549) + _e1563) + _e1577) * 0.25f));
                                } else {
                                    phi_1503_ = 0u;
                                    phi_1506_ = type_23(0f, 0f, 0f);
                                    loop {
                                        let _e1485 = phi_1503_;
                                        let _e1487 = phi_1506_;
                                        local_28 = _e1487;
                                        local_29 = _e1487;
                                        local_30 = _e1487;
                                        let _e1488 = (_e1485 < _e100);
                                        if _e1488 {
                                            let _e1489 = (_e1482 + _e1485);
                                            if (_e1489 < _e71) {
                                            } else {
                                                phi_8833_ = true;
                                                break;
                                            }
                                            let _e1493 = global_4.member[_e1489][0u];
                                            let _e1496 = global_4.member[_e1489][1u];
                                            let _e1499 = global_4.member[_e1489][2u];
                                            phi_1504_ = (_e1485 + 1u);
                                            phi_1507_ = type_23((_e1487.member + _e1493), (_e1487.member_1 + _e1496), (_e1487.member_2 + _e1499));
                                        } else {
                                            phi_1504_ = u32();
                                            phi_1507_ = type_23();
                                        }
                                        let _e1509 = phi_1504_;
                                        let _e1511 = phi_1507_;
                                        continue;
                                        continuing {
                                            phi_1503_ = _e1509;
                                            phi_1506_ = _e1511;
                                            phi_8833_ = false;
                                            break if !(_e1488);
                                        }
                                    }
                                    let _e1514 = phi_8833_;
                                    if _e1514 {
                                        break;
                                    }
                                    let _e1515 = f32(_e100);
                                    let _e1517 = local_28;
                                    let _e1521 = local_29;
                                    let _e1525 = local_30;
                                    phi_8886_ = _e1514;
                                    phi_1544_ = type_23((_e1517.member / _e1515), (_e1521.member_1 / _e1515), (_e1525.member_2 / _e1515));
                                }
                                let _e1586 = phi_8886_;
                                let _e1588 = phi_1544_;
                                if _e275 {
                                    phi_8930_ = _e1586;
                                    phi_1859_ = type_23((_e1588.member * _e233.member_1[0]), (_e1588.member_1 * _e233.member_1[0]), (_e1588.member_2 * _e233.member_1[0]));
                                    phi_1860_ = type_23();
                                } else {
                                    let _e1589 = (_e124 == 0u);
                                    if _e1589 {
                                        break;
                                    }
                                    if _e1589 {
                                        break;
                                    }
                                    let _e1604 = (((((f32((_e233.member[0] % _e124)) + 0.5f) - _e121) * _e118) + (_e292 * _e115)) - _e295);
                                    let _e1605 = (((((f32((_e233.member[0] / _e124)) + 0.5f) - _e121) * _e118) + (_e293 * _e115)) - _e297);
                                    let _e1609 = sqrt(((_e1604 * _e1604) + (_e1605 * _e1605)));
                                    if (_e1609 > 0f) {
                                        let _e1611 = (_e1609 < 1000000000000000000000000000000f);
                                        if _e1611 {
                                            let _e1612 = (_e1604 / _e1609);
                                            let _e1613 = (_e1605 / _e1609);
                                            let _e1614 = bitcast<i32>(_e88);
                                            let _e1615 = bitcast<i32>(_e91);
                                            let _e1616 = (1f / _e1612);
                                            let _e1617 = (1f / _e1613);
                                            let _e1618 = f32(_e1614);
                                            let _e1619 = f32(_e1615);
                                            if (_e1612 == 0f) {
                                                if (_e295 >= 0f) {
                                                    phi_5736_ = (_e295 < _e1618);
                                                } else {
                                                    phi_5736_ = false;
                                                }
                                                let _e1644 = phi_5736_;
                                                phi_8850_ = _e1609;
                                                phi_8840_ = 0f;
                                                phi_5753_ = _e1644;
                                            } else {
                                                let _e1622 = (-(_e295) * _e1616);
                                                let _e1624 = ((_e1618 - _e295) * _e1616);
                                                let _e1625 = (_e1622 != _e1622);
                                                if _e1625 {
                                                    phi_5764_ = true;
                                                } else {
                                                    phi_5764_ = (_e1624 <= _e1622);
                                                }
                                                let _e1628 = phi_5764_;
                                                let _e1629 = select(_e1622, _e1624, _e1628);
                                                if _e1625 {
                                                    phi_5794_ = true;
                                                } else {
                                                    phi_5794_ = (_e1624 >= _e1622);
                                                }
                                                let _e1634 = phi_5794_;
                                                let _e1635 = select(_e1622, _e1624, _e1634);
                                                if (_e1609 != _e1609) {
                                                    phi_5809_ = true;
                                                } else {
                                                    phi_5809_ = (_e1635 <= _e1609);
                                                }
                                                let _e1639 = phi_5809_;
                                                phi_8850_ = select(_e1609, _e1635, _e1639);
                                                phi_8840_ = select(0f, _e1629, (_e1629 >= 0f));
                                                phi_5753_ = true;
                                            }
                                            let _e1646 = phi_8850_;
                                            let _e1648 = phi_8840_;
                                            let _e1650 = phi_5753_;
                                            if _e1650 {
                                                if (_e1613 == 0f) {
                                                    if (_e297 >= 0f) {
                                                        phi_5823_ = (_e297 < _e1619);
                                                    } else {
                                                        phi_5823_ = false;
                                                    }
                                                    let _e1678 = phi_5823_;
                                                    phi_8858_ = _e1646;
                                                    phi_8852_ = _e1648;
                                                    phi_5840_ = _e1678;
                                                } else {
                                                    let _e1653 = (-(_e297) * _e1617);
                                                    let _e1655 = ((_e1619 - _e297) * _e1617);
                                                    let _e1656 = (_e1653 != _e1653);
                                                    if _e1656 {
                                                        phi_5851_ = true;
                                                    } else {
                                                        phi_5851_ = (_e1655 <= _e1653);
                                                    }
                                                    let _e1659 = phi_5851_;
                                                    let _e1660 = select(_e1653, _e1655, _e1659);
                                                    if (_e1648 != _e1648) {
                                                        phi_5866_ = true;
                                                    } else {
                                                        phi_5866_ = (_e1660 >= _e1648);
                                                    }
                                                    let _e1664 = phi_5866_;
                                                    if _e1656 {
                                                        phi_5881_ = true;
                                                    } else {
                                                        phi_5881_ = (_e1655 >= _e1653);
                                                    }
                                                    let _e1668 = phi_5881_;
                                                    let _e1669 = select(_e1653, _e1655, _e1668);
                                                    if (_e1646 != _e1646) {
                                                        phi_5896_ = true;
                                                    } else {
                                                        phi_5896_ = (_e1669 <= _e1646);
                                                    }
                                                    let _e1673 = phi_5896_;
                                                    phi_8858_ = select(_e1646, _e1669, _e1673);
                                                    phi_8852_ = select(_e1648, _e1660, _e1664);
                                                    phi_5840_ = true;
                                                }
                                                let _e1680 = phi_8858_;
                                                let _e1682 = phi_8852_;
                                                let _e1684 = phi_5840_;
                                                if _e1684 {
                                                    phi_5712_ = (_e1682 < _e1680);
                                                } else {
                                                    phi_5712_ = bool();
                                                }
                                                let _e1687 = phi_5712_;
                                                phi_8864_ = _e1680;
                                                phi_8861_ = _e1682;
                                                phi_5716_ = _e1687;
                                                phi_5717_ = select(true, false, _e1684);
                                            } else {
                                                phi_8864_ = _e1646;
                                                phi_8861_ = _e1648;
                                                phi_5716_ = bool();
                                                phi_5717_ = true;
                                            }
                                            let _e1690 = phi_8864_;
                                            let _e1692 = phi_8861_;
                                            let _e1694 = phi_5716_;
                                            let _e1696 = phi_5717_;
                                            phi_1603_ = 0i;
                                            phi_1606_ = 0i;
                                            phi_1608_ = ((4u * bitcast<u32>((_e1614 + _e1615))) + 16u);
                                            phi_1610_ = true;
                                            phi_1612_ = _e1692;
                                            phi_1614_ = select(_e1694, false, _e1696);
                                            phi_1616_ = 1f;
                                            phi_1618_ = type_23(0f, 0f, 0f);
                                            loop {
                                                let _e1703 = phi_1603_;
                                                let _e1705 = phi_1606_;
                                                let _e1707 = phi_1608_;
                                                let _e1709 = phi_1610_;
                                                let _e1711 = phi_1612_;
                                                let _e1713 = phi_1614_;
                                                let _e1715 = phi_1616_;
                                                let _e1717 = phi_1618_;
                                                local_31 = _e1717;
                                                local_32 = _e1715;
                                                if _e1713 {
                                                    let _e1718 = (_e1707 > 0u);
                                                    if _e1718 {
                                                        if _e1709 {
                                                            let _e1720 = (_e1711 + 0.0005f);
                                                            if (_e1720 != _e1720) {
                                                                phi_5911_ = true;
                                                            } else {
                                                                phi_5911_ = (_e1690 <= _e1720);
                                                            }
                                                            let _e1724 = phi_5911_;
                                                            let _e1725 = select(_e1720, _e1690, _e1724);
                                                            let _e1728 = floor((_e295 + (_e1612 * _e1725)));
                                                            let _e1735 = select(0i, select(select(i32(_e1728), i32(-2147483648), (_e1728 < -2147483600f)), 2147483647i, (_e1728 > 2147483500f)), (_e1728 == _e1728));
                                                            let _e1737 = select(0i, _e1735, (0i < _e1735));
                                                            let _e1738 = (_e1614 - 1i);
                                                            let _e1743 = floor((_e297 + (_e1613 * _e1725)));
                                                            let _e1750 = select(0i, select(select(i32(_e1743), i32(-2147483648), (_e1743 < -2147483600f)), 2147483647i, (_e1743 > 2147483500f)), (_e1743 == _e1743));
                                                            let _e1752 = select(0i, _e1750, (0i < _e1750));
                                                            let _e1753 = (_e1615 - 1i);
                                                            phi_1681_ = select(_e1752, _e1753, (_e1753 < _e1752));
                                                            phi_1682_ = select(_e1737, _e1738, (_e1738 < _e1737));
                                                        } else {
                                                            phi_1681_ = _e1703;
                                                            phi_1682_ = _e1705;
                                                        }
                                                        let _e1757 = phi_1681_;
                                                        let _e1759 = phi_1682_;
                                                        let _e1765 = ((bitcast<u32>(_e1757) * bitcast<u32>(_e1614)) + bitcast<u32>(_e1759));
                                                        if (_e1765 < _e68) {
                                                        } else {
                                                            phi_8866_ = true;
                                                            break;
                                                        }
                                                        let _e1768 = global_3.member[_e1765];
                                                        let _e1770 = ((_e1768 * 0.92f) - 1.5f);
                                                        let _e1771 = (_e1770 > 1f);
                                                        if _e1771 {
                                                            let _e1883 = (_e1711 + _e1770);
                                                            phi_1828_ = _e1757;
                                                            phi_1829_ = _e1759;
                                                            phi_1831_ = _e1883;
                                                            phi_1832_ = select(_e1713, false, (_e1883 >= _e1690));
                                                            phi_1833_ = _e1715;
                                                            phi_1834_ = _e1717;
                                                        } else {
                                                            let _e1772 = (_e1612 > 0f);
                                                            if _e1772 {
                                                                phi_5934_ = ((f32((_e1759 + 1i)) - _e295) * _e1616);
                                                            } else {
                                                                if (_e1612 < 0f) {
                                                                    phi_5932_ = ((f32(_e1759) - _e295) * _e1616);
                                                                } else {
                                                                    phi_5932_ = 1000000000000000000000000000000f;
                                                                }
                                                                let _e1778 = phi_5932_;
                                                                phi_5934_ = _e1778;
                                                            }
                                                            let _e1784 = phi_5934_;
                                                            let _e1785 = (_e1613 > 0f);
                                                            if _e1785 {
                                                                phi_5953_ = ((f32((_e1757 + 1i)) - _e297) * _e1617);
                                                            } else {
                                                                if (_e1613 < 0f) {
                                                                    phi_5951_ = ((f32(_e1757) - _e297) * _e1617);
                                                                } else {
                                                                    phi_5951_ = 1000000000000000000000000000000f;
                                                                }
                                                                let _e1791 = phi_5951_;
                                                                phi_5953_ = _e1791;
                                                            }
                                                            let _e1797 = phi_5953_;
                                                            if (_e1784 != _e1784) {
                                                                phi_5964_ = true;
                                                            } else {
                                                                phi_5964_ = (_e1797 <= _e1784);
                                                            }
                                                            let _e1801 = phi_5964_;
                                                            let _e1802 = select(_e1784, _e1797, _e1801);
                                                            if (_e1802 != _e1802) {
                                                                phi_5979_ = true;
                                                            } else {
                                                                phi_5979_ = (_e1690 <= _e1802);
                                                            }
                                                            let _e1806 = phi_5979_;
                                                            let _e1807 = select(_e1802, _e1690, _e1806);
                                                            let _e1808 = (_e1765 < _e65);
                                                            if _e1808 {
                                                            } else {
                                                                phi_8866_ = true;
                                                                break;
                                                            }
                                                            let _e1811 = global_2.member[_e1765][3u];
                                                            if (_e1811 > 0f) {
                                                                if (_e1807 > _e1711) {
                                                                    let _e1817 = exp((-(_e1811) * (_e1807 - _e1711)));
                                                                    if _e1808 {
                                                                    } else {
                                                                        phi_8866_ = true;
                                                                        break;
                                                                    }
                                                                    let _e1821 = global_2.member[_e1765][0u];
                                                                    let _e1824 = global_2.member[_e1765][1u];
                                                                    let _e1827 = global_2.member[_e1765][2u];
                                                                    let _e1828 = ((1f - _e1817) * _e1715);
                                                                    let _e1839 = (_e1715 * _e1817);
                                                                    let _e1840 = (_e1839 < 0.0001f);
                                                                    phi_1771_ = select(_e1713, false, _e1840);
                                                                    phi_1772_ = select(_e1839, 0f, _e1840);
                                                                    phi_1773_ = type_23((_e1717.member + (_e1821 * _e1828)), (_e1717.member_1 + (_e1824 * _e1828)), (_e1717.member_2 + (_e1827 * _e1828)));
                                                                } else {
                                                                    phi_1771_ = _e1713;
                                                                    phi_1772_ = _e1715;
                                                                    phi_1773_ = _e1717;
                                                                }
                                                                let _e1844 = phi_1771_;
                                                                let _e1846 = phi_1772_;
                                                                let _e1848 = phi_1773_;
                                                                phi_1774_ = _e1844;
                                                                phi_1775_ = _e1846;
                                                                phi_1776_ = _e1848;
                                                            } else {
                                                                phi_1774_ = _e1713;
                                                                phi_1775_ = _e1715;
                                                                phi_1776_ = _e1717;
                                                            }
                                                            let _e1850 = phi_1774_;
                                                            let _e1852 = phi_1775_;
                                                            let _e1854 = phi_1776_;
                                                            if (_e1711 != _e1711) {
                                                                phi_6018_ = true;
                                                            } else {
                                                                phi_6018_ = (_e1807 >= _e1711);
                                                            }
                                                            let _e1860 = phi_6018_;
                                                            if (_e1784 <= _e1797) {
                                                                phi_1793_ = (_e1759 + select(-1i, 1i, _e1772));
                                                            } else {
                                                                phi_1793_ = _e1759;
                                                            }
                                                            let _e1866 = phi_1793_;
                                                            if (_e1797 <= _e1784) {
                                                                phi_1804_ = (_e1757 + select(-1i, 1i, _e1785));
                                                            } else {
                                                                phi_1804_ = _e1757;
                                                            }
                                                            let _e1871 = phi_1804_;
                                                            if (_e1866 < 0i) {
                                                                phi_1823_ = true;
                                                            } else {
                                                                if (_e1871 < 0i) {
                                                                    phi_1822_ = true;
                                                                } else {
                                                                    if (_e1866 >= _e1614) {
                                                                        phi_1821_ = true;
                                                                    } else {
                                                                        phi_1821_ = (_e1871 >= _e1615);
                                                                    }
                                                                    let _e1877 = phi_1821_;
                                                                    phi_1822_ = _e1877;
                                                                }
                                                                let _e1879 = phi_1822_;
                                                                phi_1823_ = _e1879;
                                                            }
                                                            let _e1881 = phi_1823_;
                                                            phi_1828_ = _e1871;
                                                            phi_1829_ = _e1866;
                                                            phi_1831_ = select(_e1711, _e1807, _e1860);
                                                            phi_1832_ = select(select(_e1850, false, (_e1807 >= _e1690)), false, _e1881);
                                                            phi_1833_ = _e1852;
                                                            phi_1834_ = _e1854;
                                                        }
                                                        let _e1887 = phi_1828_;
                                                        let _e1889 = phi_1829_;
                                                        let _e1891 = phi_1831_;
                                                        let _e1893 = phi_1832_;
                                                        let _e1895 = phi_1833_;
                                                        let _e1897 = phi_1834_;
                                                        phi_1835_ = _e1887;
                                                        phi_1836_ = _e1889;
                                                        phi_1837_ = (_e1707 - 1u);
                                                        phi_1838_ = select(select(_e1709, false, _e1709), true, _e1771);
                                                        phi_1839_ = _e1891;
                                                        phi_1840_ = _e1893;
                                                        phi_1841_ = _e1895;
                                                        phi_1842_ = _e1897;
                                                    } else {
                                                        phi_1835_ = i32();
                                                        phi_1836_ = i32();
                                                        phi_1837_ = u32();
                                                        phi_1838_ = bool();
                                                        phi_1839_ = f32();
                                                        phi_1840_ = bool();
                                                        phi_1841_ = f32();
                                                        phi_1842_ = type_23();
                                                    }
                                                    let _e1900 = phi_1835_;
                                                    let _e1902 = phi_1836_;
                                                    let _e1904 = phi_1837_;
                                                    let _e1906 = phi_1838_;
                                                    let _e1908 = phi_1839_;
                                                    let _e1910 = phi_1840_;
                                                    let _e1912 = phi_1841_;
                                                    let _e1914 = phi_1842_;
                                                    phi_1604_ = _e1900;
                                                    phi_1607_ = _e1902;
                                                    phi_1609_ = _e1904;
                                                    phi_1611_ = _e1906;
                                                    phi_1613_ = _e1908;
                                                    phi_1615_ = _e1910;
                                                    phi_1617_ = _e1912;
                                                    phi_1619_ = _e1914;
                                                    phi_1843_ = _e1718;
                                                } else {
                                                    phi_1604_ = i32();
                                                    phi_1607_ = i32();
                                                    phi_1609_ = u32();
                                                    phi_1611_ = bool();
                                                    phi_1613_ = f32();
                                                    phi_1615_ = bool();
                                                    phi_1617_ = f32();
                                                    phi_1619_ = type_23();
                                                    phi_1843_ = false;
                                                }
                                                let _e1916 = phi_1604_;
                                                let _e1918 = phi_1607_;
                                                let _e1920 = phi_1609_;
                                                let _e1922 = phi_1611_;
                                                let _e1924 = phi_1613_;
                                                let _e1926 = phi_1615_;
                                                let _e1928 = phi_1617_;
                                                let _e1930 = phi_1619_;
                                                let _e1932 = phi_1843_;
                                                continue;
                                                continuing {
                                                    phi_1603_ = _e1916;
                                                    phi_1606_ = _e1918;
                                                    phi_1608_ = _e1920;
                                                    phi_1610_ = _e1922;
                                                    phi_1612_ = _e1924;
                                                    phi_1614_ = _e1926;
                                                    phi_1616_ = _e1928;
                                                    phi_1618_ = _e1930;
                                                    phi_8866_ = _e1586;
                                                    break if !(_e1932);
                                                }
                                            }
                                            let _e1935 = phi_8866_;
                                            if _e1935 {
                                                break;
                                            }
                                            let _e1937 = local_31;
                                            let _e1939 = local_32;
                                            phi_8933_ = _e1935;
                                            phi_1845_ = type_25(_e1937, _e1939);
                                        } else {
                                            phi_8933_ = _e1586;
                                            phi_1845_ = type_25();
                                        }
                                        let _e1942 = phi_8933_;
                                        let _e1944 = phi_1845_;
                                        phi_8932_ = _e1942;
                                        phi_1847_ = _e1944;
                                        phi_1848_ = select(true, false, _e1611);
                                    } else {
                                        phi_8932_ = _e1586;
                                        phi_1847_ = type_25();
                                        phi_1848_ = true;
                                    }
                                    let _e1947 = phi_8932_;
                                    let _e1949 = phi_1847_;
                                    let _e1951 = phi_1848_;
                                    if _e1951 {
                                        phi_1853_ = type_25(type_23(0f, 0f, 0f), 1f);
                                    } else {
                                        phi_1853_ = _e1949;
                                    }
                                    let _e1953 = phi_1853_;
                                    phi_8930_ = _e1947;
                                    phi_1859_ = type_23();
                                    phi_1860_ = type_23(((_e1953.member.member + (_e1588.member * _e1953.member_1)) * _e233.member_1[0]), ((_e1953.member.member_1 + (_e1588.member_1 * _e1953.member_1)) * _e233.member_1[0]), ((_e1953.member.member_2 + (_e1588.member_2 * _e1953.member_1)) * _e233.member_1[0]));
                                }
                                let _e1980 = phi_8930_;
                                let _e1982 = phi_1859_;
                                let _e1984 = phi_1860_;
                                phi_8929_ = _e1980;
                                phi_1861_ = _e1982;
                                phi_1862_ = _e1984;
                            }
                            let _e1986 = phi_8929_;
                            let _e1988 = phi_1861_;
                            let _e1990 = phi_1862_;
                            if select(_e275, true, _e1472) {
                                phi_1867_ = _e1988;
                            } else {
                                phi_1867_ = _e1990;
                            }
                            let _e1993 = phi_1867_;
                            let _e1994 = (_e233.member_1[1] <= 0f);
                            if _e1994 {
                                phi_9027_ = _e1986;
                                phi_2375_ = type_23(0f, 0f, 0f);
                                phi_2376_ = type_23();
                            } else {
                                let _e1996 = ((_e233.member[1] * _e641) + _e286);
                                if (_e100 == 0u) {
                                    break;
                                }
                                let _e1998 = (_e97 / _e100);
                                let _e1999 = (_e1998 == 0u);
                                if _e1999 {
                                    break;
                                }
                                if _e1999 {
                                    break;
                                }
                                let _e2004 = (((_e1996 / _e1998) * _e97) + ((_e1996 % _e1998) * _e100));
                                if (_e100 == 4u) {
                                    if (_e2004 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e2054 = global_4.member[_e2004][0u];
                                    let _e2057 = global_4.member[_e2004][1u];
                                    let _e2060 = global_4.member[_e2004][2u];
                                    let _e2061 = (_e2004 + 1u);
                                    if (_e2061 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e2065 = global_4.member[_e2061][0u];
                                    let _e2068 = global_4.member[_e2061][1u];
                                    let _e2071 = global_4.member[_e2061][2u];
                                    let _e2075 = (_e2004 + 2u);
                                    if (_e2075 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e2079 = global_4.member[_e2075][0u];
                                    let _e2082 = global_4.member[_e2075][1u];
                                    let _e2085 = global_4.member[_e2075][2u];
                                    let _e2089 = (_e2004 + 3u);
                                    if (_e2089 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e2093 = global_4.member[_e2089][0u];
                                    let _e2096 = global_4.member[_e2089][1u];
                                    let _e2099 = global_4.member[_e2089][2u];
                                    phi_8984_ = _e1986;
                                    phi_2058_ = type_23(((((_e2054 + _e2065) + _e2079) + _e2093) * 0.25f), ((((_e2057 + _e2068) + _e2082) + _e2096) * 0.25f), ((((_e2060 + _e2071) + _e2085) + _e2099) * 0.25f));
                                } else {
                                    phi_2017_ = 0u;
                                    phi_2020_ = type_23(0f, 0f, 0f);
                                    loop {
                                        let _e2007 = phi_2017_;
                                        let _e2009 = phi_2020_;
                                        local_33 = _e2009;
                                        local_34 = _e2009;
                                        local_35 = _e2009;
                                        let _e2010 = (_e2007 < _e100);
                                        if _e2010 {
                                            let _e2011 = (_e2004 + _e2007);
                                            if (_e2011 < _e71) {
                                            } else {
                                                phi_8925_ = true;
                                                break;
                                            }
                                            let _e2015 = global_4.member[_e2011][0u];
                                            let _e2018 = global_4.member[_e2011][1u];
                                            let _e2021 = global_4.member[_e2011][2u];
                                            phi_2018_ = (_e2007 + 1u);
                                            phi_2021_ = type_23((_e2009.member + _e2015), (_e2009.member_1 + _e2018), (_e2009.member_2 + _e2021));
                                        } else {
                                            phi_2018_ = u32();
                                            phi_2021_ = type_23();
                                        }
                                        let _e2031 = phi_2018_;
                                        let _e2033 = phi_2021_;
                                        continue;
                                        continuing {
                                            phi_2017_ = _e2031;
                                            phi_2020_ = _e2033;
                                            phi_8925_ = _e1986;
                                            break if !(_e2010);
                                        }
                                    }
                                    let _e2036 = phi_8925_;
                                    if _e2036 {
                                        break;
                                    }
                                    let _e2037 = f32(_e100);
                                    let _e2039 = local_33;
                                    let _e2043 = local_34;
                                    let _e2047 = local_35;
                                    phi_8984_ = _e2036;
                                    phi_2058_ = type_23((_e2039.member / _e2037), (_e2043.member_1 / _e2037), (_e2047.member_2 / _e2037));
                                }
                                let _e2108 = phi_8984_;
                                let _e2110 = phi_2058_;
                                if _e275 {
                                    phi_9028_ = _e2108;
                                    phi_2373_ = type_23((_e2110.member * _e233.member_1[1]), (_e2110.member_1 * _e233.member_1[1]), (_e2110.member_2 * _e233.member_1[1]));
                                    phi_2374_ = type_23();
                                } else {
                                    let _e2111 = (_e124 == 0u);
                                    if _e2111 {
                                        break;
                                    }
                                    if _e2111 {
                                        break;
                                    }
                                    let _e2126 = (((((f32((_e233.member[1] % _e124)) + 0.5f) - _e121) * _e118) + (_e292 * _e115)) - _e295);
                                    let _e2127 = (((((f32((_e233.member[1] / _e124)) + 0.5f) - _e121) * _e118) + (_e293 * _e115)) - _e297);
                                    let _e2131 = sqrt(((_e2126 * _e2126) + (_e2127 * _e2127)));
                                    if (_e2131 > 0f) {
                                        let _e2133 = (_e2131 < 1000000000000000000000000000000f);
                                        if _e2133 {
                                            let _e2134 = (_e2126 / _e2131);
                                            let _e2135 = (_e2127 / _e2131);
                                            let _e2136 = bitcast<i32>(_e88);
                                            let _e2137 = bitcast<i32>(_e91);
                                            let _e2138 = (1f / _e2134);
                                            let _e2139 = (1f / _e2135);
                                            let _e2140 = f32(_e2136);
                                            let _e2141 = f32(_e2137);
                                            if (_e2134 == 0f) {
                                                if (_e295 >= 0f) {
                                                    phi_6193_ = (_e295 < _e2140);
                                                } else {
                                                    phi_6193_ = false;
                                                }
                                                let _e2166 = phi_6193_;
                                                phi_8948_ = _e2131;
                                                phi_8938_ = 0f;
                                                phi_6210_ = _e2166;
                                            } else {
                                                let _e2144 = (-(_e295) * _e2138);
                                                let _e2146 = ((_e2140 - _e295) * _e2138);
                                                let _e2147 = (_e2144 != _e2144);
                                                if _e2147 {
                                                    phi_6221_ = true;
                                                } else {
                                                    phi_6221_ = (_e2146 <= _e2144);
                                                }
                                                let _e2150 = phi_6221_;
                                                let _e2151 = select(_e2144, _e2146, _e2150);
                                                if _e2147 {
                                                    phi_6251_ = true;
                                                } else {
                                                    phi_6251_ = (_e2146 >= _e2144);
                                                }
                                                let _e2156 = phi_6251_;
                                                let _e2157 = select(_e2144, _e2146, _e2156);
                                                if (_e2131 != _e2131) {
                                                    phi_6266_ = true;
                                                } else {
                                                    phi_6266_ = (_e2157 <= _e2131);
                                                }
                                                let _e2161 = phi_6266_;
                                                phi_8948_ = select(_e2131, _e2157, _e2161);
                                                phi_8938_ = select(0f, _e2151, (_e2151 >= 0f));
                                                phi_6210_ = true;
                                            }
                                            let _e2168 = phi_8948_;
                                            let _e2170 = phi_8938_;
                                            let _e2172 = phi_6210_;
                                            if _e2172 {
                                                if (_e2135 == 0f) {
                                                    if (_e297 >= 0f) {
                                                        phi_6280_ = (_e297 < _e2141);
                                                    } else {
                                                        phi_6280_ = false;
                                                    }
                                                    let _e2200 = phi_6280_;
                                                    phi_8956_ = _e2168;
                                                    phi_8950_ = _e2170;
                                                    phi_6297_ = _e2200;
                                                } else {
                                                    let _e2175 = (-(_e297) * _e2139);
                                                    let _e2177 = ((_e2141 - _e297) * _e2139);
                                                    let _e2178 = (_e2175 != _e2175);
                                                    if _e2178 {
                                                        phi_6308_ = true;
                                                    } else {
                                                        phi_6308_ = (_e2177 <= _e2175);
                                                    }
                                                    let _e2181 = phi_6308_;
                                                    let _e2182 = select(_e2175, _e2177, _e2181);
                                                    if (_e2170 != _e2170) {
                                                        phi_6323_ = true;
                                                    } else {
                                                        phi_6323_ = (_e2182 >= _e2170);
                                                    }
                                                    let _e2186 = phi_6323_;
                                                    if _e2178 {
                                                        phi_6338_ = true;
                                                    } else {
                                                        phi_6338_ = (_e2177 >= _e2175);
                                                    }
                                                    let _e2190 = phi_6338_;
                                                    let _e2191 = select(_e2175, _e2177, _e2190);
                                                    if (_e2168 != _e2168) {
                                                        phi_6353_ = true;
                                                    } else {
                                                        phi_6353_ = (_e2191 <= _e2168);
                                                    }
                                                    let _e2195 = phi_6353_;
                                                    phi_8956_ = select(_e2168, _e2191, _e2195);
                                                    phi_8950_ = select(_e2170, _e2182, _e2186);
                                                    phi_6297_ = true;
                                                }
                                                let _e2202 = phi_8956_;
                                                let _e2204 = phi_8950_;
                                                let _e2206 = phi_6297_;
                                                if _e2206 {
                                                    phi_6169_ = (_e2204 < _e2202);
                                                } else {
                                                    phi_6169_ = bool();
                                                }
                                                let _e2209 = phi_6169_;
                                                phi_8962_ = _e2202;
                                                phi_8959_ = _e2204;
                                                phi_6173_ = _e2209;
                                                phi_6174_ = select(true, false, _e2206);
                                            } else {
                                                phi_8962_ = _e2168;
                                                phi_8959_ = _e2170;
                                                phi_6173_ = bool();
                                                phi_6174_ = true;
                                            }
                                            let _e2212 = phi_8962_;
                                            let _e2214 = phi_8959_;
                                            let _e2216 = phi_6173_;
                                            let _e2218 = phi_6174_;
                                            phi_2117_ = 0i;
                                            phi_2120_ = 0i;
                                            phi_2122_ = ((4u * bitcast<u32>((_e2136 + _e2137))) + 16u);
                                            phi_2124_ = true;
                                            phi_2126_ = _e2214;
                                            phi_2128_ = select(_e2216, false, _e2218);
                                            phi_2130_ = 1f;
                                            phi_2132_ = type_23(0f, 0f, 0f);
                                            loop {
                                                let _e2225 = phi_2117_;
                                                let _e2227 = phi_2120_;
                                                let _e2229 = phi_2122_;
                                                let _e2231 = phi_2124_;
                                                let _e2233 = phi_2126_;
                                                let _e2235 = phi_2128_;
                                                let _e2237 = phi_2130_;
                                                let _e2239 = phi_2132_;
                                                local_36 = _e2239;
                                                local_37 = _e2237;
                                                if _e2235 {
                                                    let _e2240 = (_e2229 > 0u);
                                                    if _e2240 {
                                                        if _e2231 {
                                                            let _e2242 = (_e2233 + 0.0005f);
                                                            if (_e2242 != _e2242) {
                                                                phi_6368_ = true;
                                                            } else {
                                                                phi_6368_ = (_e2212 <= _e2242);
                                                            }
                                                            let _e2246 = phi_6368_;
                                                            let _e2247 = select(_e2242, _e2212, _e2246);
                                                            let _e2250 = floor((_e295 + (_e2134 * _e2247)));
                                                            let _e2257 = select(0i, select(select(i32(_e2250), i32(-2147483648), (_e2250 < -2147483600f)), 2147483647i, (_e2250 > 2147483500f)), (_e2250 == _e2250));
                                                            let _e2259 = select(0i, _e2257, (0i < _e2257));
                                                            let _e2260 = (_e2136 - 1i);
                                                            let _e2265 = floor((_e297 + (_e2135 * _e2247)));
                                                            let _e2272 = select(0i, select(select(i32(_e2265), i32(-2147483648), (_e2265 < -2147483600f)), 2147483647i, (_e2265 > 2147483500f)), (_e2265 == _e2265));
                                                            let _e2274 = select(0i, _e2272, (0i < _e2272));
                                                            let _e2275 = (_e2137 - 1i);
                                                            phi_2195_ = select(_e2274, _e2275, (_e2275 < _e2274));
                                                            phi_2196_ = select(_e2259, _e2260, (_e2260 < _e2259));
                                                        } else {
                                                            phi_2195_ = _e2225;
                                                            phi_2196_ = _e2227;
                                                        }
                                                        let _e2279 = phi_2195_;
                                                        let _e2281 = phi_2196_;
                                                        let _e2287 = ((bitcast<u32>(_e2279) * bitcast<u32>(_e2136)) + bitcast<u32>(_e2281));
                                                        if (_e2287 < _e68) {
                                                        } else {
                                                            phi_8964_ = true;
                                                            break;
                                                        }
                                                        let _e2290 = global_3.member[_e2287];
                                                        let _e2292 = ((_e2290 * 0.92f) - 1.5f);
                                                        let _e2293 = (_e2292 > 1f);
                                                        if _e2293 {
                                                            let _e2405 = (_e2233 + _e2292);
                                                            phi_2342_ = _e2279;
                                                            phi_2343_ = _e2281;
                                                            phi_2345_ = _e2405;
                                                            phi_2346_ = select(_e2235, false, (_e2405 >= _e2212));
                                                            phi_2347_ = _e2237;
                                                            phi_2348_ = _e2239;
                                                        } else {
                                                            let _e2294 = (_e2134 > 0f);
                                                            if _e2294 {
                                                                phi_6391_ = ((f32((_e2281 + 1i)) - _e295) * _e2138);
                                                            } else {
                                                                if (_e2134 < 0f) {
                                                                    phi_6389_ = ((f32(_e2281) - _e295) * _e2138);
                                                                } else {
                                                                    phi_6389_ = 1000000000000000000000000000000f;
                                                                }
                                                                let _e2300 = phi_6389_;
                                                                phi_6391_ = _e2300;
                                                            }
                                                            let _e2306 = phi_6391_;
                                                            let _e2307 = (_e2135 > 0f);
                                                            if _e2307 {
                                                                phi_6410_ = ((f32((_e2279 + 1i)) - _e297) * _e2139);
                                                            } else {
                                                                if (_e2135 < 0f) {
                                                                    phi_6408_ = ((f32(_e2279) - _e297) * _e2139);
                                                                } else {
                                                                    phi_6408_ = 1000000000000000000000000000000f;
                                                                }
                                                                let _e2313 = phi_6408_;
                                                                phi_6410_ = _e2313;
                                                            }
                                                            let _e2319 = phi_6410_;
                                                            if (_e2306 != _e2306) {
                                                                phi_6421_ = true;
                                                            } else {
                                                                phi_6421_ = (_e2319 <= _e2306);
                                                            }
                                                            let _e2323 = phi_6421_;
                                                            let _e2324 = select(_e2306, _e2319, _e2323);
                                                            if (_e2324 != _e2324) {
                                                                phi_6436_ = true;
                                                            } else {
                                                                phi_6436_ = (_e2212 <= _e2324);
                                                            }
                                                            let _e2328 = phi_6436_;
                                                            let _e2329 = select(_e2324, _e2212, _e2328);
                                                            let _e2330 = (_e2287 < _e65);
                                                            if _e2330 {
                                                            } else {
                                                                phi_8964_ = true;
                                                                break;
                                                            }
                                                            let _e2333 = global_2.member[_e2287][3u];
                                                            if (_e2333 > 0f) {
                                                                if (_e2329 > _e2233) {
                                                                    let _e2339 = exp((-(_e2333) * (_e2329 - _e2233)));
                                                                    if _e2330 {
                                                                    } else {
                                                                        phi_8964_ = true;
                                                                        break;
                                                                    }
                                                                    let _e2343 = global_2.member[_e2287][0u];
                                                                    let _e2346 = global_2.member[_e2287][1u];
                                                                    let _e2349 = global_2.member[_e2287][2u];
                                                                    let _e2350 = ((1f - _e2339) * _e2237);
                                                                    let _e2361 = (_e2237 * _e2339);
                                                                    let _e2362 = (_e2361 < 0.0001f);
                                                                    phi_2285_ = select(_e2235, false, _e2362);
                                                                    phi_2286_ = select(_e2361, 0f, _e2362);
                                                                    phi_2287_ = type_23((_e2239.member + (_e2343 * _e2350)), (_e2239.member_1 + (_e2346 * _e2350)), (_e2239.member_2 + (_e2349 * _e2350)));
                                                                } else {
                                                                    phi_2285_ = _e2235;
                                                                    phi_2286_ = _e2237;
                                                                    phi_2287_ = _e2239;
                                                                }
                                                                let _e2366 = phi_2285_;
                                                                let _e2368 = phi_2286_;
                                                                let _e2370 = phi_2287_;
                                                                phi_2288_ = _e2366;
                                                                phi_2289_ = _e2368;
                                                                phi_2290_ = _e2370;
                                                            } else {
                                                                phi_2288_ = _e2235;
                                                                phi_2289_ = _e2237;
                                                                phi_2290_ = _e2239;
                                                            }
                                                            let _e2372 = phi_2288_;
                                                            let _e2374 = phi_2289_;
                                                            let _e2376 = phi_2290_;
                                                            if (_e2233 != _e2233) {
                                                                phi_6475_ = true;
                                                            } else {
                                                                phi_6475_ = (_e2329 >= _e2233);
                                                            }
                                                            let _e2382 = phi_6475_;
                                                            if (_e2306 <= _e2319) {
                                                                phi_2307_ = (_e2281 + select(-1i, 1i, _e2294));
                                                            } else {
                                                                phi_2307_ = _e2281;
                                                            }
                                                            let _e2388 = phi_2307_;
                                                            if (_e2319 <= _e2306) {
                                                                phi_2318_ = (_e2279 + select(-1i, 1i, _e2307));
                                                            } else {
                                                                phi_2318_ = _e2279;
                                                            }
                                                            let _e2393 = phi_2318_;
                                                            if (_e2388 < 0i) {
                                                                phi_2337_ = true;
                                                            } else {
                                                                if (_e2393 < 0i) {
                                                                    phi_2336_ = true;
                                                                } else {
                                                                    if (_e2388 >= _e2136) {
                                                                        phi_2335_ = true;
                                                                    } else {
                                                                        phi_2335_ = (_e2393 >= _e2137);
                                                                    }
                                                                    let _e2399 = phi_2335_;
                                                                    phi_2336_ = _e2399;
                                                                }
                                                                let _e2401 = phi_2336_;
                                                                phi_2337_ = _e2401;
                                                            }
                                                            let _e2403 = phi_2337_;
                                                            phi_2342_ = _e2393;
                                                            phi_2343_ = _e2388;
                                                            phi_2345_ = select(_e2233, _e2329, _e2382);
                                                            phi_2346_ = select(select(_e2372, false, (_e2329 >= _e2212)), false, _e2403);
                                                            phi_2347_ = _e2374;
                                                            phi_2348_ = _e2376;
                                                        }
                                                        let _e2409 = phi_2342_;
                                                        let _e2411 = phi_2343_;
                                                        let _e2413 = phi_2345_;
                                                        let _e2415 = phi_2346_;
                                                        let _e2417 = phi_2347_;
                                                        let _e2419 = phi_2348_;
                                                        phi_2349_ = _e2409;
                                                        phi_2350_ = _e2411;
                                                        phi_2351_ = (_e2229 - 1u);
                                                        phi_2352_ = select(select(_e2231, false, _e2231), true, _e2293);
                                                        phi_2353_ = _e2413;
                                                        phi_2354_ = _e2415;
                                                        phi_2355_ = _e2417;
                                                        phi_2356_ = _e2419;
                                                    } else {
                                                        phi_2349_ = i32();
                                                        phi_2350_ = i32();
                                                        phi_2351_ = u32();
                                                        phi_2352_ = bool();
                                                        phi_2353_ = f32();
                                                        phi_2354_ = bool();
                                                        phi_2355_ = f32();
                                                        phi_2356_ = type_23();
                                                    }
                                                    let _e2422 = phi_2349_;
                                                    let _e2424 = phi_2350_;
                                                    let _e2426 = phi_2351_;
                                                    let _e2428 = phi_2352_;
                                                    let _e2430 = phi_2353_;
                                                    let _e2432 = phi_2354_;
                                                    let _e2434 = phi_2355_;
                                                    let _e2436 = phi_2356_;
                                                    phi_2118_ = _e2422;
                                                    phi_2121_ = _e2424;
                                                    phi_2123_ = _e2426;
                                                    phi_2125_ = _e2428;
                                                    phi_2127_ = _e2430;
                                                    phi_2129_ = _e2432;
                                                    phi_2131_ = _e2434;
                                                    phi_2133_ = _e2436;
                                                    phi_2357_ = _e2240;
                                                } else {
                                                    phi_2118_ = i32();
                                                    phi_2121_ = i32();
                                                    phi_2123_ = u32();
                                                    phi_2125_ = bool();
                                                    phi_2127_ = f32();
                                                    phi_2129_ = bool();
                                                    phi_2131_ = f32();
                                                    phi_2133_ = type_23();
                                                    phi_2357_ = false;
                                                }
                                                let _e2438 = phi_2118_;
                                                let _e2440 = phi_2121_;
                                                let _e2442 = phi_2123_;
                                                let _e2444 = phi_2125_;
                                                let _e2446 = phi_2127_;
                                                let _e2448 = phi_2129_;
                                                let _e2450 = phi_2131_;
                                                let _e2452 = phi_2133_;
                                                let _e2454 = phi_2357_;
                                                continue;
                                                continuing {
                                                    phi_2117_ = _e2438;
                                                    phi_2120_ = _e2440;
                                                    phi_2122_ = _e2442;
                                                    phi_2124_ = _e2444;
                                                    phi_2126_ = _e2446;
                                                    phi_2128_ = _e2448;
                                                    phi_2130_ = _e2450;
                                                    phi_2132_ = _e2452;
                                                    phi_8964_ = _e2108;
                                                    break if !(_e2454);
                                                }
                                            }
                                            let _e2457 = phi_8964_;
                                            if _e2457 {
                                                break;
                                            }
                                            let _e2459 = local_36;
                                            let _e2461 = local_37;
                                            phi_9031_ = _e2457;
                                            phi_2359_ = type_25(_e2459, _e2461);
                                        } else {
                                            phi_9031_ = _e2108;
                                            phi_2359_ = type_25();
                                        }
                                        let _e2464 = phi_9031_;
                                        let _e2466 = phi_2359_;
                                        phi_9030_ = _e2464;
                                        phi_2361_ = _e2466;
                                        phi_2362_ = select(true, false, _e2133);
                                    } else {
                                        phi_9030_ = _e2108;
                                        phi_2361_ = type_25();
                                        phi_2362_ = true;
                                    }
                                    let _e2469 = phi_9030_;
                                    let _e2471 = phi_2361_;
                                    let _e2473 = phi_2362_;
                                    if _e2473 {
                                        phi_2367_ = type_25(type_23(0f, 0f, 0f), 1f);
                                    } else {
                                        phi_2367_ = _e2471;
                                    }
                                    let _e2475 = phi_2367_;
                                    phi_9028_ = _e2469;
                                    phi_2373_ = type_23();
                                    phi_2374_ = type_23(((_e2475.member.member + (_e2110.member * _e2475.member_1)) * _e233.member_1[1]), ((_e2475.member.member_1 + (_e2110.member_1 * _e2475.member_1)) * _e233.member_1[1]), ((_e2475.member.member_2 + (_e2110.member_2 * _e2475.member_1)) * _e233.member_1[1]));
                                }
                                let _e2502 = phi_9028_;
                                let _e2504 = phi_2373_;
                                let _e2506 = phi_2374_;
                                phi_9027_ = _e2502;
                                phi_2375_ = _e2504;
                                phi_2376_ = _e2506;
                            }
                            let _e2508 = phi_9027_;
                            let _e2510 = phi_2375_;
                            let _e2512 = phi_2376_;
                            if select(_e275, true, _e1994) {
                                phi_2381_ = _e2510;
                            } else {
                                phi_2381_ = _e2512;
                            }
                            let _e2515 = phi_2381_;
                            let _e2525 = (_e233.member_1[2] <= 0f);
                            if _e2525 {
                                phi_9125_ = _e2508;
                                phi_2890_ = type_23(0f, 0f, 0f);
                                phi_2891_ = type_23();
                            } else {
                                let _e2527 = ((_e233.member[2] * _e641) + _e286);
                                if (_e100 == 0u) {
                                    break;
                                }
                                let _e2529 = (_e97 / _e100);
                                let _e2530 = (_e2529 == 0u);
                                if _e2530 {
                                    break;
                                }
                                if _e2530 {
                                    break;
                                }
                                let _e2535 = (((_e2527 / _e2529) * _e97) + ((_e2527 % _e2529) * _e100));
                                if (_e100 == 4u) {
                                    if (_e2535 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e2585 = global_4.member[_e2535][0u];
                                    let _e2588 = global_4.member[_e2535][1u];
                                    let _e2591 = global_4.member[_e2535][2u];
                                    let _e2592 = (_e2535 + 1u);
                                    if (_e2592 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e2596 = global_4.member[_e2592][0u];
                                    let _e2599 = global_4.member[_e2592][1u];
                                    let _e2602 = global_4.member[_e2592][2u];
                                    let _e2606 = (_e2535 + 2u);
                                    if (_e2606 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e2610 = global_4.member[_e2606][0u];
                                    let _e2613 = global_4.member[_e2606][1u];
                                    let _e2616 = global_4.member[_e2606][2u];
                                    let _e2620 = (_e2535 + 3u);
                                    if (_e2620 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e2624 = global_4.member[_e2620][0u];
                                    let _e2627 = global_4.member[_e2620][1u];
                                    let _e2630 = global_4.member[_e2620][2u];
                                    phi_9082_ = _e2508;
                                    phi_2573_ = type_23(((((_e2585 + _e2596) + _e2610) + _e2624) * 0.25f), ((((_e2588 + _e2599) + _e2613) + _e2627) * 0.25f), ((((_e2591 + _e2602) + _e2616) + _e2630) * 0.25f));
                                } else {
                                    phi_2532_ = 0u;
                                    phi_2535_ = type_23(0f, 0f, 0f);
                                    loop {
                                        let _e2538 = phi_2532_;
                                        let _e2540 = phi_2535_;
                                        local_38 = _e2540;
                                        local_39 = _e2540;
                                        local_40 = _e2540;
                                        let _e2541 = (_e2538 < _e100);
                                        if _e2541 {
                                            let _e2542 = (_e2535 + _e2538);
                                            if (_e2542 < _e71) {
                                            } else {
                                                phi_9023_ = true;
                                                break;
                                            }
                                            let _e2546 = global_4.member[_e2542][0u];
                                            let _e2549 = global_4.member[_e2542][1u];
                                            let _e2552 = global_4.member[_e2542][2u];
                                            phi_2533_ = (_e2538 + 1u);
                                            phi_2536_ = type_23((_e2540.member + _e2546), (_e2540.member_1 + _e2549), (_e2540.member_2 + _e2552));
                                        } else {
                                            phi_2533_ = u32();
                                            phi_2536_ = type_23();
                                        }
                                        let _e2562 = phi_2533_;
                                        let _e2564 = phi_2536_;
                                        continue;
                                        continuing {
                                            phi_2532_ = _e2562;
                                            phi_2535_ = _e2564;
                                            phi_9023_ = _e2508;
                                            break if !(_e2541);
                                        }
                                    }
                                    let _e2567 = phi_9023_;
                                    if _e2567 {
                                        break;
                                    }
                                    let _e2568 = f32(_e100);
                                    let _e2570 = local_38;
                                    let _e2574 = local_39;
                                    let _e2578 = local_40;
                                    phi_9082_ = _e2567;
                                    phi_2573_ = type_23((_e2570.member / _e2568), (_e2574.member_1 / _e2568), (_e2578.member_2 / _e2568));
                                }
                                let _e2639 = phi_9082_;
                                let _e2641 = phi_2573_;
                                if _e275 {
                                    phi_9126_ = _e2639;
                                    phi_2888_ = type_23((_e2641.member * _e233.member_1[2]), (_e2641.member_1 * _e233.member_1[2]), (_e2641.member_2 * _e233.member_1[2]));
                                    phi_2889_ = type_23();
                                } else {
                                    let _e2642 = (_e124 == 0u);
                                    if _e2642 {
                                        break;
                                    }
                                    if _e2642 {
                                        break;
                                    }
                                    let _e2657 = (((((f32((_e233.member[2] % _e124)) + 0.5f) - _e121) * _e118) + (_e292 * _e115)) - _e295);
                                    let _e2658 = (((((f32((_e233.member[2] / _e124)) + 0.5f) - _e121) * _e118) + (_e293 * _e115)) - _e297);
                                    let _e2662 = sqrt(((_e2657 * _e2657) + (_e2658 * _e2658)));
                                    if (_e2662 > 0f) {
                                        let _e2664 = (_e2662 < 1000000000000000000000000000000f);
                                        if _e2664 {
                                            let _e2665 = (_e2657 / _e2662);
                                            let _e2666 = (_e2658 / _e2662);
                                            let _e2667 = bitcast<i32>(_e88);
                                            let _e2668 = bitcast<i32>(_e91);
                                            let _e2669 = (1f / _e2665);
                                            let _e2670 = (1f / _e2666);
                                            let _e2671 = f32(_e2667);
                                            let _e2672 = f32(_e2668);
                                            if (_e2665 == 0f) {
                                                if (_e295 >= 0f) {
                                                    phi_6662_ = (_e295 < _e2671);
                                                } else {
                                                    phi_6662_ = false;
                                                }
                                                let _e2697 = phi_6662_;
                                                phi_9046_ = _e2662;
                                                phi_9036_ = 0f;
                                                phi_6679_ = _e2697;
                                            } else {
                                                let _e2675 = (-(_e295) * _e2669);
                                                let _e2677 = ((_e2671 - _e295) * _e2669);
                                                let _e2678 = (_e2675 != _e2675);
                                                if _e2678 {
                                                    phi_6690_ = true;
                                                } else {
                                                    phi_6690_ = (_e2677 <= _e2675);
                                                }
                                                let _e2681 = phi_6690_;
                                                let _e2682 = select(_e2675, _e2677, _e2681);
                                                if _e2678 {
                                                    phi_6720_ = true;
                                                } else {
                                                    phi_6720_ = (_e2677 >= _e2675);
                                                }
                                                let _e2687 = phi_6720_;
                                                let _e2688 = select(_e2675, _e2677, _e2687);
                                                if (_e2662 != _e2662) {
                                                    phi_6735_ = true;
                                                } else {
                                                    phi_6735_ = (_e2688 <= _e2662);
                                                }
                                                let _e2692 = phi_6735_;
                                                phi_9046_ = select(_e2662, _e2688, _e2692);
                                                phi_9036_ = select(0f, _e2682, (_e2682 >= 0f));
                                                phi_6679_ = true;
                                            }
                                            let _e2699 = phi_9046_;
                                            let _e2701 = phi_9036_;
                                            let _e2703 = phi_6679_;
                                            if _e2703 {
                                                if (_e2666 == 0f) {
                                                    if (_e297 >= 0f) {
                                                        phi_6749_ = (_e297 < _e2672);
                                                    } else {
                                                        phi_6749_ = false;
                                                    }
                                                    let _e2731 = phi_6749_;
                                                    phi_9054_ = _e2699;
                                                    phi_9048_ = _e2701;
                                                    phi_6766_ = _e2731;
                                                } else {
                                                    let _e2706 = (-(_e297) * _e2670);
                                                    let _e2708 = ((_e2672 - _e297) * _e2670);
                                                    let _e2709 = (_e2706 != _e2706);
                                                    if _e2709 {
                                                        phi_6777_ = true;
                                                    } else {
                                                        phi_6777_ = (_e2708 <= _e2706);
                                                    }
                                                    let _e2712 = phi_6777_;
                                                    let _e2713 = select(_e2706, _e2708, _e2712);
                                                    if (_e2701 != _e2701) {
                                                        phi_6792_ = true;
                                                    } else {
                                                        phi_6792_ = (_e2713 >= _e2701);
                                                    }
                                                    let _e2717 = phi_6792_;
                                                    if _e2709 {
                                                        phi_6807_ = true;
                                                    } else {
                                                        phi_6807_ = (_e2708 >= _e2706);
                                                    }
                                                    let _e2721 = phi_6807_;
                                                    let _e2722 = select(_e2706, _e2708, _e2721);
                                                    if (_e2699 != _e2699) {
                                                        phi_6822_ = true;
                                                    } else {
                                                        phi_6822_ = (_e2722 <= _e2699);
                                                    }
                                                    let _e2726 = phi_6822_;
                                                    phi_9054_ = select(_e2699, _e2722, _e2726);
                                                    phi_9048_ = select(_e2701, _e2713, _e2717);
                                                    phi_6766_ = true;
                                                }
                                                let _e2733 = phi_9054_;
                                                let _e2735 = phi_9048_;
                                                let _e2737 = phi_6766_;
                                                if _e2737 {
                                                    phi_6638_ = (_e2735 < _e2733);
                                                } else {
                                                    phi_6638_ = bool();
                                                }
                                                let _e2740 = phi_6638_;
                                                phi_9060_ = _e2733;
                                                phi_9057_ = _e2735;
                                                phi_6642_ = _e2740;
                                                phi_6643_ = select(true, false, _e2737);
                                            } else {
                                                phi_9060_ = _e2699;
                                                phi_9057_ = _e2701;
                                                phi_6642_ = bool();
                                                phi_6643_ = true;
                                            }
                                            let _e2743 = phi_9060_;
                                            let _e2745 = phi_9057_;
                                            let _e2747 = phi_6642_;
                                            let _e2749 = phi_6643_;
                                            phi_2632_ = 0i;
                                            phi_2635_ = 0i;
                                            phi_2637_ = ((4u * bitcast<u32>((_e2667 + _e2668))) + 16u);
                                            phi_2639_ = true;
                                            phi_2641_ = _e2745;
                                            phi_2643_ = select(_e2747, false, _e2749);
                                            phi_2645_ = 1f;
                                            phi_2647_ = type_23(0f, 0f, 0f);
                                            loop {
                                                let _e2756 = phi_2632_;
                                                let _e2758 = phi_2635_;
                                                let _e2760 = phi_2637_;
                                                let _e2762 = phi_2639_;
                                                let _e2764 = phi_2641_;
                                                let _e2766 = phi_2643_;
                                                let _e2768 = phi_2645_;
                                                let _e2770 = phi_2647_;
                                                local_41 = _e2770;
                                                local_42 = _e2768;
                                                if _e2766 {
                                                    let _e2771 = (_e2760 > 0u);
                                                    if _e2771 {
                                                        if _e2762 {
                                                            let _e2773 = (_e2764 + 0.0005f);
                                                            if (_e2773 != _e2773) {
                                                                phi_6837_ = true;
                                                            } else {
                                                                phi_6837_ = (_e2743 <= _e2773);
                                                            }
                                                            let _e2777 = phi_6837_;
                                                            let _e2778 = select(_e2773, _e2743, _e2777);
                                                            let _e2781 = floor((_e295 + (_e2665 * _e2778)));
                                                            let _e2788 = select(0i, select(select(i32(_e2781), i32(-2147483648), (_e2781 < -2147483600f)), 2147483647i, (_e2781 > 2147483500f)), (_e2781 == _e2781));
                                                            let _e2790 = select(0i, _e2788, (0i < _e2788));
                                                            let _e2791 = (_e2667 - 1i);
                                                            let _e2796 = floor((_e297 + (_e2666 * _e2778)));
                                                            let _e2803 = select(0i, select(select(i32(_e2796), i32(-2147483648), (_e2796 < -2147483600f)), 2147483647i, (_e2796 > 2147483500f)), (_e2796 == _e2796));
                                                            let _e2805 = select(0i, _e2803, (0i < _e2803));
                                                            let _e2806 = (_e2668 - 1i);
                                                            phi_2710_ = select(_e2805, _e2806, (_e2806 < _e2805));
                                                            phi_2711_ = select(_e2790, _e2791, (_e2791 < _e2790));
                                                        } else {
                                                            phi_2710_ = _e2756;
                                                            phi_2711_ = _e2758;
                                                        }
                                                        let _e2810 = phi_2710_;
                                                        let _e2812 = phi_2711_;
                                                        let _e2818 = ((bitcast<u32>(_e2810) * bitcast<u32>(_e2667)) + bitcast<u32>(_e2812));
                                                        if (_e2818 < _e68) {
                                                        } else {
                                                            phi_9062_ = true;
                                                            break;
                                                        }
                                                        let _e2821 = global_3.member[_e2818];
                                                        let _e2823 = ((_e2821 * 0.92f) - 1.5f);
                                                        let _e2824 = (_e2823 > 1f);
                                                        if _e2824 {
                                                            let _e2936 = (_e2764 + _e2823);
                                                            phi_2857_ = _e2810;
                                                            phi_2858_ = _e2812;
                                                            phi_2860_ = _e2936;
                                                            phi_2861_ = select(_e2766, false, (_e2936 >= _e2743));
                                                            phi_2862_ = _e2768;
                                                            phi_2863_ = _e2770;
                                                        } else {
                                                            let _e2825 = (_e2665 > 0f);
                                                            if _e2825 {
                                                                phi_6860_ = ((f32((_e2812 + 1i)) - _e295) * _e2669);
                                                            } else {
                                                                if (_e2665 < 0f) {
                                                                    phi_6858_ = ((f32(_e2812) - _e295) * _e2669);
                                                                } else {
                                                                    phi_6858_ = 1000000000000000000000000000000f;
                                                                }
                                                                let _e2831 = phi_6858_;
                                                                phi_6860_ = _e2831;
                                                            }
                                                            let _e2837 = phi_6860_;
                                                            let _e2838 = (_e2666 > 0f);
                                                            if _e2838 {
                                                                phi_6879_ = ((f32((_e2810 + 1i)) - _e297) * _e2670);
                                                            } else {
                                                                if (_e2666 < 0f) {
                                                                    phi_6877_ = ((f32(_e2810) - _e297) * _e2670);
                                                                } else {
                                                                    phi_6877_ = 1000000000000000000000000000000f;
                                                                }
                                                                let _e2844 = phi_6877_;
                                                                phi_6879_ = _e2844;
                                                            }
                                                            let _e2850 = phi_6879_;
                                                            if (_e2837 != _e2837) {
                                                                phi_6890_ = true;
                                                            } else {
                                                                phi_6890_ = (_e2850 <= _e2837);
                                                            }
                                                            let _e2854 = phi_6890_;
                                                            let _e2855 = select(_e2837, _e2850, _e2854);
                                                            if (_e2855 != _e2855) {
                                                                phi_6905_ = true;
                                                            } else {
                                                                phi_6905_ = (_e2743 <= _e2855);
                                                            }
                                                            let _e2859 = phi_6905_;
                                                            let _e2860 = select(_e2855, _e2743, _e2859);
                                                            let _e2861 = (_e2818 < _e65);
                                                            if _e2861 {
                                                            } else {
                                                                phi_9062_ = true;
                                                                break;
                                                            }
                                                            let _e2864 = global_2.member[_e2818][3u];
                                                            if (_e2864 > 0f) {
                                                                if (_e2860 > _e2764) {
                                                                    let _e2870 = exp((-(_e2864) * (_e2860 - _e2764)));
                                                                    if _e2861 {
                                                                    } else {
                                                                        phi_9062_ = true;
                                                                        break;
                                                                    }
                                                                    let _e2874 = global_2.member[_e2818][0u];
                                                                    let _e2877 = global_2.member[_e2818][1u];
                                                                    let _e2880 = global_2.member[_e2818][2u];
                                                                    let _e2881 = ((1f - _e2870) * _e2768);
                                                                    let _e2892 = (_e2768 * _e2870);
                                                                    let _e2893 = (_e2892 < 0.0001f);
                                                                    phi_2800_ = select(_e2766, false, _e2893);
                                                                    phi_2801_ = select(_e2892, 0f, _e2893);
                                                                    phi_2802_ = type_23((_e2770.member + (_e2874 * _e2881)), (_e2770.member_1 + (_e2877 * _e2881)), (_e2770.member_2 + (_e2880 * _e2881)));
                                                                } else {
                                                                    phi_2800_ = _e2766;
                                                                    phi_2801_ = _e2768;
                                                                    phi_2802_ = _e2770;
                                                                }
                                                                let _e2897 = phi_2800_;
                                                                let _e2899 = phi_2801_;
                                                                let _e2901 = phi_2802_;
                                                                phi_2803_ = _e2897;
                                                                phi_2804_ = _e2899;
                                                                phi_2805_ = _e2901;
                                                            } else {
                                                                phi_2803_ = _e2766;
                                                                phi_2804_ = _e2768;
                                                                phi_2805_ = _e2770;
                                                            }
                                                            let _e2903 = phi_2803_;
                                                            let _e2905 = phi_2804_;
                                                            let _e2907 = phi_2805_;
                                                            if (_e2764 != _e2764) {
                                                                phi_6944_ = true;
                                                            } else {
                                                                phi_6944_ = (_e2860 >= _e2764);
                                                            }
                                                            let _e2913 = phi_6944_;
                                                            if (_e2837 <= _e2850) {
                                                                phi_2822_ = (_e2812 + select(-1i, 1i, _e2825));
                                                            } else {
                                                                phi_2822_ = _e2812;
                                                            }
                                                            let _e2919 = phi_2822_;
                                                            if (_e2850 <= _e2837) {
                                                                phi_2833_ = (_e2810 + select(-1i, 1i, _e2838));
                                                            } else {
                                                                phi_2833_ = _e2810;
                                                            }
                                                            let _e2924 = phi_2833_;
                                                            if (_e2919 < 0i) {
                                                                phi_2852_ = true;
                                                            } else {
                                                                if (_e2924 < 0i) {
                                                                    phi_2851_ = true;
                                                                } else {
                                                                    if (_e2919 >= _e2667) {
                                                                        phi_2850_ = true;
                                                                    } else {
                                                                        phi_2850_ = (_e2924 >= _e2668);
                                                                    }
                                                                    let _e2930 = phi_2850_;
                                                                    phi_2851_ = _e2930;
                                                                }
                                                                let _e2932 = phi_2851_;
                                                                phi_2852_ = _e2932;
                                                            }
                                                            let _e2934 = phi_2852_;
                                                            phi_2857_ = _e2924;
                                                            phi_2858_ = _e2919;
                                                            phi_2860_ = select(_e2764, _e2860, _e2913);
                                                            phi_2861_ = select(select(_e2903, false, (_e2860 >= _e2743)), false, _e2934);
                                                            phi_2862_ = _e2905;
                                                            phi_2863_ = _e2907;
                                                        }
                                                        let _e2940 = phi_2857_;
                                                        let _e2942 = phi_2858_;
                                                        let _e2944 = phi_2860_;
                                                        let _e2946 = phi_2861_;
                                                        let _e2948 = phi_2862_;
                                                        let _e2950 = phi_2863_;
                                                        phi_2864_ = _e2940;
                                                        phi_2865_ = _e2942;
                                                        phi_2866_ = (_e2760 - 1u);
                                                        phi_2867_ = select(select(_e2762, false, _e2762), true, _e2824);
                                                        phi_2868_ = _e2944;
                                                        phi_2869_ = _e2946;
                                                        phi_2870_ = _e2948;
                                                        phi_2871_ = _e2950;
                                                    } else {
                                                        phi_2864_ = i32();
                                                        phi_2865_ = i32();
                                                        phi_2866_ = u32();
                                                        phi_2867_ = bool();
                                                        phi_2868_ = f32();
                                                        phi_2869_ = bool();
                                                        phi_2870_ = f32();
                                                        phi_2871_ = type_23();
                                                    }
                                                    let _e2953 = phi_2864_;
                                                    let _e2955 = phi_2865_;
                                                    let _e2957 = phi_2866_;
                                                    let _e2959 = phi_2867_;
                                                    let _e2961 = phi_2868_;
                                                    let _e2963 = phi_2869_;
                                                    let _e2965 = phi_2870_;
                                                    let _e2967 = phi_2871_;
                                                    phi_2633_ = _e2953;
                                                    phi_2636_ = _e2955;
                                                    phi_2638_ = _e2957;
                                                    phi_2640_ = _e2959;
                                                    phi_2642_ = _e2961;
                                                    phi_2644_ = _e2963;
                                                    phi_2646_ = _e2965;
                                                    phi_2648_ = _e2967;
                                                    phi_2872_ = _e2771;
                                                } else {
                                                    phi_2633_ = i32();
                                                    phi_2636_ = i32();
                                                    phi_2638_ = u32();
                                                    phi_2640_ = bool();
                                                    phi_2642_ = f32();
                                                    phi_2644_ = bool();
                                                    phi_2646_ = f32();
                                                    phi_2648_ = type_23();
                                                    phi_2872_ = false;
                                                }
                                                let _e2969 = phi_2633_;
                                                let _e2971 = phi_2636_;
                                                let _e2973 = phi_2638_;
                                                let _e2975 = phi_2640_;
                                                let _e2977 = phi_2642_;
                                                let _e2979 = phi_2644_;
                                                let _e2981 = phi_2646_;
                                                let _e2983 = phi_2648_;
                                                let _e2985 = phi_2872_;
                                                continue;
                                                continuing {
                                                    phi_2632_ = _e2969;
                                                    phi_2635_ = _e2971;
                                                    phi_2637_ = _e2973;
                                                    phi_2639_ = _e2975;
                                                    phi_2641_ = _e2977;
                                                    phi_2643_ = _e2979;
                                                    phi_2645_ = _e2981;
                                                    phi_2647_ = _e2983;
                                                    phi_9062_ = _e2639;
                                                    break if !(_e2985);
                                                }
                                            }
                                            let _e2988 = phi_9062_;
                                            if _e2988 {
                                                break;
                                            }
                                            let _e2990 = local_41;
                                            let _e2992 = local_42;
                                            phi_9129_ = _e2988;
                                            phi_2874_ = type_25(_e2990, _e2992);
                                        } else {
                                            phi_9129_ = _e2639;
                                            phi_2874_ = type_25();
                                        }
                                        let _e2995 = phi_9129_;
                                        let _e2997 = phi_2874_;
                                        phi_9128_ = _e2995;
                                        phi_2876_ = _e2997;
                                        phi_2877_ = select(true, false, _e2664);
                                    } else {
                                        phi_9128_ = _e2639;
                                        phi_2876_ = type_25();
                                        phi_2877_ = true;
                                    }
                                    let _e3000 = phi_9128_;
                                    let _e3002 = phi_2876_;
                                    let _e3004 = phi_2877_;
                                    if _e3004 {
                                        phi_2882_ = type_25(type_23(0f, 0f, 0f), 1f);
                                    } else {
                                        phi_2882_ = _e3002;
                                    }
                                    let _e3006 = phi_2882_;
                                    phi_9126_ = _e3000;
                                    phi_2888_ = type_23();
                                    phi_2889_ = type_23(((_e3006.member.member + (_e2641.member * _e3006.member_1)) * _e233.member_1[2]), ((_e3006.member.member_1 + (_e2641.member_1 * _e3006.member_1)) * _e233.member_1[2]), ((_e3006.member.member_2 + (_e2641.member_2 * _e3006.member_1)) * _e233.member_1[2]));
                                }
                                let _e3033 = phi_9126_;
                                let _e3035 = phi_2888_;
                                let _e3037 = phi_2889_;
                                phi_9125_ = _e3033;
                                phi_2890_ = _e3035;
                                phi_2891_ = _e3037;
                            }
                            let _e3039 = phi_9125_;
                            let _e3041 = phi_2890_;
                            let _e3043 = phi_2891_;
                            if select(_e275, true, _e2525) {
                                phi_2896_ = _e3041;
                            } else {
                                phi_2896_ = _e3043;
                            }
                            let _e3046 = phi_2896_;
                            let _e3053 = (_e233.member_1[3] <= 0f);
                            if _e3053 {
                                phi_3405_ = type_23(0f, 0f, 0f);
                                phi_3406_ = type_23();
                            } else {
                                let _e3055 = ((_e233.member[3] * _e641) + _e286);
                                if (_e100 == 0u) {
                                    break;
                                }
                                let _e3057 = (_e97 / _e100);
                                let _e3058 = (_e3057 == 0u);
                                if _e3058 {
                                    break;
                                }
                                if _e3058 {
                                    break;
                                }
                                let _e3063 = (((_e3055 / _e3057) * _e97) + ((_e3055 % _e3057) * _e100));
                                if (_e100 == 4u) {
                                    if (_e3063 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e3113 = global_4.member[_e3063][0u];
                                    let _e3116 = global_4.member[_e3063][1u];
                                    let _e3119 = global_4.member[_e3063][2u];
                                    let _e3120 = (_e3063 + 1u);
                                    if (_e3120 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e3124 = global_4.member[_e3120][0u];
                                    let _e3127 = global_4.member[_e3120][1u];
                                    let _e3130 = global_4.member[_e3120][2u];
                                    let _e3134 = (_e3063 + 2u);
                                    if (_e3134 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e3138 = global_4.member[_e3134][0u];
                                    let _e3141 = global_4.member[_e3134][1u];
                                    let _e3144 = global_4.member[_e3134][2u];
                                    let _e3148 = (_e3063 + 3u);
                                    if (_e3148 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e3152 = global_4.member[_e3148][0u];
                                    let _e3155 = global_4.member[_e3148][1u];
                                    let _e3158 = global_4.member[_e3148][2u];
                                    phi_9180_ = _e3039;
                                    phi_3088_ = type_23(((((_e3113 + _e3124) + _e3138) + _e3152) * 0.25f), ((((_e3116 + _e3127) + _e3141) + _e3155) * 0.25f), ((((_e3119 + _e3130) + _e3144) + _e3158) * 0.25f));
                                } else {
                                    phi_3047_ = 0u;
                                    phi_3050_ = type_23(0f, 0f, 0f);
                                    loop {
                                        let _e3066 = phi_3047_;
                                        let _e3068 = phi_3050_;
                                        local_43 = _e3068;
                                        local_44 = _e3068;
                                        local_45 = _e3068;
                                        let _e3069 = (_e3066 < _e100);
                                        if _e3069 {
                                            let _e3070 = (_e3063 + _e3066);
                                            if (_e3070 < _e71) {
                                            } else {
                                                phi_9121_ = true;
                                                break;
                                            }
                                            let _e3074 = global_4.member[_e3070][0u];
                                            let _e3077 = global_4.member[_e3070][1u];
                                            let _e3080 = global_4.member[_e3070][2u];
                                            phi_3048_ = (_e3066 + 1u);
                                            phi_3051_ = type_23((_e3068.member + _e3074), (_e3068.member_1 + _e3077), (_e3068.member_2 + _e3080));
                                        } else {
                                            phi_3048_ = u32();
                                            phi_3051_ = type_23();
                                        }
                                        let _e3090 = phi_3048_;
                                        let _e3092 = phi_3051_;
                                        continue;
                                        continuing {
                                            phi_3047_ = _e3090;
                                            phi_3050_ = _e3092;
                                            phi_9121_ = _e3039;
                                            break if !(_e3069);
                                        }
                                    }
                                    let _e3095 = phi_9121_;
                                    if _e3095 {
                                        break;
                                    }
                                    let _e3096 = f32(_e100);
                                    let _e3098 = local_43;
                                    let _e3102 = local_44;
                                    let _e3106 = local_45;
                                    phi_9180_ = _e3095;
                                    phi_3088_ = type_23((_e3098.member / _e3096), (_e3102.member_1 / _e3096), (_e3106.member_2 / _e3096));
                                }
                                let _e3167 = phi_9180_;
                                let _e3169 = phi_3088_;
                                if _e275 {
                                    phi_3403_ = type_23((_e3169.member * _e233.member_1[3]), (_e3169.member_1 * _e233.member_1[3]), (_e3169.member_2 * _e233.member_1[3]));
                                    phi_3404_ = type_23();
                                } else {
                                    let _e3170 = (_e124 == 0u);
                                    if _e3170 {
                                        break;
                                    }
                                    if _e3170 {
                                        break;
                                    }
                                    let _e3185 = (((((f32((_e233.member[3] % _e124)) + 0.5f) - _e121) * _e118) + (_e292 * _e115)) - _e295);
                                    let _e3186 = (((((f32((_e233.member[3] / _e124)) + 0.5f) - _e121) * _e118) + (_e293 * _e115)) - _e297);
                                    let _e3190 = sqrt(((_e3185 * _e3185) + (_e3186 * _e3186)));
                                    if (_e3190 > 0f) {
                                        let _e3192 = (_e3190 < 1000000000000000000000000000000f);
                                        if _e3192 {
                                            let _e3193 = (_e3185 / _e3190);
                                            let _e3194 = (_e3186 / _e3190);
                                            let _e3195 = bitcast<i32>(_e88);
                                            let _e3196 = bitcast<i32>(_e91);
                                            let _e3197 = (1f / _e3193);
                                            let _e3198 = (1f / _e3194);
                                            let _e3199 = f32(_e3195);
                                            let _e3200 = f32(_e3196);
                                            if (_e3193 == 0f) {
                                                if (_e295 >= 0f) {
                                                    phi_7131_ = (_e295 < _e3199);
                                                } else {
                                                    phi_7131_ = false;
                                                }
                                                let _e3225 = phi_7131_;
                                                phi_9144_ = _e3190;
                                                phi_9134_ = 0f;
                                                phi_7148_ = _e3225;
                                            } else {
                                                let _e3203 = (-(_e295) * _e3197);
                                                let _e3205 = ((_e3199 - _e295) * _e3197);
                                                let _e3206 = (_e3203 != _e3203);
                                                if _e3206 {
                                                    phi_7159_ = true;
                                                } else {
                                                    phi_7159_ = (_e3205 <= _e3203);
                                                }
                                                let _e3209 = phi_7159_;
                                                let _e3210 = select(_e3203, _e3205, _e3209);
                                                if _e3206 {
                                                    phi_7189_ = true;
                                                } else {
                                                    phi_7189_ = (_e3205 >= _e3203);
                                                }
                                                let _e3215 = phi_7189_;
                                                let _e3216 = select(_e3203, _e3205, _e3215);
                                                if (_e3190 != _e3190) {
                                                    phi_7204_ = true;
                                                } else {
                                                    phi_7204_ = (_e3216 <= _e3190);
                                                }
                                                let _e3220 = phi_7204_;
                                                phi_9144_ = select(_e3190, _e3216, _e3220);
                                                phi_9134_ = select(0f, _e3210, (_e3210 >= 0f));
                                                phi_7148_ = true;
                                            }
                                            let _e3227 = phi_9144_;
                                            let _e3229 = phi_9134_;
                                            let _e3231 = phi_7148_;
                                            if _e3231 {
                                                if (_e3194 == 0f) {
                                                    if (_e297 >= 0f) {
                                                        phi_7218_ = (_e297 < _e3200);
                                                    } else {
                                                        phi_7218_ = false;
                                                    }
                                                    let _e3259 = phi_7218_;
                                                    phi_9152_ = _e3227;
                                                    phi_9146_ = _e3229;
                                                    phi_7235_ = _e3259;
                                                } else {
                                                    let _e3234 = (-(_e297) * _e3198);
                                                    let _e3236 = ((_e3200 - _e297) * _e3198);
                                                    let _e3237 = (_e3234 != _e3234);
                                                    if _e3237 {
                                                        phi_7246_ = true;
                                                    } else {
                                                        phi_7246_ = (_e3236 <= _e3234);
                                                    }
                                                    let _e3240 = phi_7246_;
                                                    let _e3241 = select(_e3234, _e3236, _e3240);
                                                    if (_e3229 != _e3229) {
                                                        phi_7261_ = true;
                                                    } else {
                                                        phi_7261_ = (_e3241 >= _e3229);
                                                    }
                                                    let _e3245 = phi_7261_;
                                                    if _e3237 {
                                                        phi_7276_ = true;
                                                    } else {
                                                        phi_7276_ = (_e3236 >= _e3234);
                                                    }
                                                    let _e3249 = phi_7276_;
                                                    let _e3250 = select(_e3234, _e3236, _e3249);
                                                    if (_e3227 != _e3227) {
                                                        phi_7291_ = true;
                                                    } else {
                                                        phi_7291_ = (_e3250 <= _e3227);
                                                    }
                                                    let _e3254 = phi_7291_;
                                                    phi_9152_ = select(_e3227, _e3250, _e3254);
                                                    phi_9146_ = select(_e3229, _e3241, _e3245);
                                                    phi_7235_ = true;
                                                }
                                                let _e3261 = phi_9152_;
                                                let _e3263 = phi_9146_;
                                                let _e3265 = phi_7235_;
                                                if _e3265 {
                                                    phi_7107_ = (_e3263 < _e3261);
                                                } else {
                                                    phi_7107_ = bool();
                                                }
                                                let _e3268 = phi_7107_;
                                                phi_9158_ = _e3261;
                                                phi_9155_ = _e3263;
                                                phi_7111_ = _e3268;
                                                phi_7112_ = select(true, false, _e3265);
                                            } else {
                                                phi_9158_ = _e3227;
                                                phi_9155_ = _e3229;
                                                phi_7111_ = bool();
                                                phi_7112_ = true;
                                            }
                                            let _e3271 = phi_9158_;
                                            let _e3273 = phi_9155_;
                                            let _e3275 = phi_7111_;
                                            let _e3277 = phi_7112_;
                                            phi_3147_ = 0i;
                                            phi_3150_ = 0i;
                                            phi_3152_ = ((4u * bitcast<u32>((_e3195 + _e3196))) + 16u);
                                            phi_3154_ = true;
                                            phi_3156_ = _e3273;
                                            phi_3158_ = select(_e3275, false, _e3277);
                                            phi_3160_ = 1f;
                                            phi_3162_ = type_23(0f, 0f, 0f);
                                            loop {
                                                let _e3284 = phi_3147_;
                                                let _e3286 = phi_3150_;
                                                let _e3288 = phi_3152_;
                                                let _e3290 = phi_3154_;
                                                let _e3292 = phi_3156_;
                                                let _e3294 = phi_3158_;
                                                let _e3296 = phi_3160_;
                                                let _e3298 = phi_3162_;
                                                local_46 = _e3298;
                                                local_47 = _e3296;
                                                if _e3294 {
                                                    let _e3299 = (_e3288 > 0u);
                                                    if _e3299 {
                                                        if _e3290 {
                                                            let _e3301 = (_e3292 + 0.0005f);
                                                            if (_e3301 != _e3301) {
                                                                phi_7306_ = true;
                                                            } else {
                                                                phi_7306_ = (_e3271 <= _e3301);
                                                            }
                                                            let _e3305 = phi_7306_;
                                                            let _e3306 = select(_e3301, _e3271, _e3305);
                                                            let _e3309 = floor((_e295 + (_e3193 * _e3306)));
                                                            let _e3316 = select(0i, select(select(i32(_e3309), i32(-2147483648), (_e3309 < -2147483600f)), 2147483647i, (_e3309 > 2147483500f)), (_e3309 == _e3309));
                                                            let _e3318 = select(0i, _e3316, (0i < _e3316));
                                                            let _e3319 = (_e3195 - 1i);
                                                            let _e3324 = floor((_e297 + (_e3194 * _e3306)));
                                                            let _e3331 = select(0i, select(select(i32(_e3324), i32(-2147483648), (_e3324 < -2147483600f)), 2147483647i, (_e3324 > 2147483500f)), (_e3324 == _e3324));
                                                            let _e3333 = select(0i, _e3331, (0i < _e3331));
                                                            let _e3334 = (_e3196 - 1i);
                                                            phi_3225_ = select(_e3333, _e3334, (_e3334 < _e3333));
                                                            phi_3226_ = select(_e3318, _e3319, (_e3319 < _e3318));
                                                        } else {
                                                            phi_3225_ = _e3284;
                                                            phi_3226_ = _e3286;
                                                        }
                                                        let _e3338 = phi_3225_;
                                                        let _e3340 = phi_3226_;
                                                        let _e3346 = ((bitcast<u32>(_e3338) * bitcast<u32>(_e3195)) + bitcast<u32>(_e3340));
                                                        if (_e3346 < _e68) {
                                                        } else {
                                                            phi_9160_ = true;
                                                            break;
                                                        }
                                                        let _e3349 = global_3.member[_e3346];
                                                        let _e3351 = ((_e3349 * 0.92f) - 1.5f);
                                                        let _e3352 = (_e3351 > 1f);
                                                        if _e3352 {
                                                            let _e3464 = (_e3292 + _e3351);
                                                            phi_3372_ = _e3338;
                                                            phi_3373_ = _e3340;
                                                            phi_3375_ = _e3464;
                                                            phi_3376_ = select(_e3294, false, (_e3464 >= _e3271));
                                                            phi_3377_ = _e3296;
                                                            phi_3378_ = _e3298;
                                                        } else {
                                                            let _e3353 = (_e3193 > 0f);
                                                            if _e3353 {
                                                                phi_7329_ = ((f32((_e3340 + 1i)) - _e295) * _e3197);
                                                            } else {
                                                                if (_e3193 < 0f) {
                                                                    phi_7327_ = ((f32(_e3340) - _e295) * _e3197);
                                                                } else {
                                                                    phi_7327_ = 1000000000000000000000000000000f;
                                                                }
                                                                let _e3359 = phi_7327_;
                                                                phi_7329_ = _e3359;
                                                            }
                                                            let _e3365 = phi_7329_;
                                                            let _e3366 = (_e3194 > 0f);
                                                            if _e3366 {
                                                                phi_7348_ = ((f32((_e3338 + 1i)) - _e297) * _e3198);
                                                            } else {
                                                                if (_e3194 < 0f) {
                                                                    phi_7346_ = ((f32(_e3338) - _e297) * _e3198);
                                                                } else {
                                                                    phi_7346_ = 1000000000000000000000000000000f;
                                                                }
                                                                let _e3372 = phi_7346_;
                                                                phi_7348_ = _e3372;
                                                            }
                                                            let _e3378 = phi_7348_;
                                                            if (_e3365 != _e3365) {
                                                                phi_7359_ = true;
                                                            } else {
                                                                phi_7359_ = (_e3378 <= _e3365);
                                                            }
                                                            let _e3382 = phi_7359_;
                                                            let _e3383 = select(_e3365, _e3378, _e3382);
                                                            if (_e3383 != _e3383) {
                                                                phi_7374_ = true;
                                                            } else {
                                                                phi_7374_ = (_e3271 <= _e3383);
                                                            }
                                                            let _e3387 = phi_7374_;
                                                            let _e3388 = select(_e3383, _e3271, _e3387);
                                                            let _e3389 = (_e3346 < _e65);
                                                            if _e3389 {
                                                            } else {
                                                                phi_9160_ = true;
                                                                break;
                                                            }
                                                            let _e3392 = global_2.member[_e3346][3u];
                                                            if (_e3392 > 0f) {
                                                                if (_e3388 > _e3292) {
                                                                    let _e3398 = exp((-(_e3392) * (_e3388 - _e3292)));
                                                                    if _e3389 {
                                                                    } else {
                                                                        phi_9160_ = true;
                                                                        break;
                                                                    }
                                                                    let _e3402 = global_2.member[_e3346][0u];
                                                                    let _e3405 = global_2.member[_e3346][1u];
                                                                    let _e3408 = global_2.member[_e3346][2u];
                                                                    let _e3409 = ((1f - _e3398) * _e3296);
                                                                    let _e3420 = (_e3296 * _e3398);
                                                                    let _e3421 = (_e3420 < 0.0001f);
                                                                    phi_3315_ = select(_e3294, false, _e3421);
                                                                    phi_3316_ = select(_e3420, 0f, _e3421);
                                                                    phi_3317_ = type_23((_e3298.member + (_e3402 * _e3409)), (_e3298.member_1 + (_e3405 * _e3409)), (_e3298.member_2 + (_e3408 * _e3409)));
                                                                } else {
                                                                    phi_3315_ = _e3294;
                                                                    phi_3316_ = _e3296;
                                                                    phi_3317_ = _e3298;
                                                                }
                                                                let _e3425 = phi_3315_;
                                                                let _e3427 = phi_3316_;
                                                                let _e3429 = phi_3317_;
                                                                phi_3318_ = _e3425;
                                                                phi_3319_ = _e3427;
                                                                phi_3320_ = _e3429;
                                                            } else {
                                                                phi_3318_ = _e3294;
                                                                phi_3319_ = _e3296;
                                                                phi_3320_ = _e3298;
                                                            }
                                                            let _e3431 = phi_3318_;
                                                            let _e3433 = phi_3319_;
                                                            let _e3435 = phi_3320_;
                                                            if (_e3292 != _e3292) {
                                                                phi_7413_ = true;
                                                            } else {
                                                                phi_7413_ = (_e3388 >= _e3292);
                                                            }
                                                            let _e3441 = phi_7413_;
                                                            if (_e3365 <= _e3378) {
                                                                phi_3337_ = (_e3340 + select(-1i, 1i, _e3353));
                                                            } else {
                                                                phi_3337_ = _e3340;
                                                            }
                                                            let _e3447 = phi_3337_;
                                                            if (_e3378 <= _e3365) {
                                                                phi_3348_ = (_e3338 + select(-1i, 1i, _e3366));
                                                            } else {
                                                                phi_3348_ = _e3338;
                                                            }
                                                            let _e3452 = phi_3348_;
                                                            if (_e3447 < 0i) {
                                                                phi_3367_ = true;
                                                            } else {
                                                                if (_e3452 < 0i) {
                                                                    phi_3366_ = true;
                                                                } else {
                                                                    if (_e3447 >= _e3195) {
                                                                        phi_3365_ = true;
                                                                    } else {
                                                                        phi_3365_ = (_e3452 >= _e3196);
                                                                    }
                                                                    let _e3458 = phi_3365_;
                                                                    phi_3366_ = _e3458;
                                                                }
                                                                let _e3460 = phi_3366_;
                                                                phi_3367_ = _e3460;
                                                            }
                                                            let _e3462 = phi_3367_;
                                                            phi_3372_ = _e3452;
                                                            phi_3373_ = _e3447;
                                                            phi_3375_ = select(_e3292, _e3388, _e3441);
                                                            phi_3376_ = select(select(_e3431, false, (_e3388 >= _e3271)), false, _e3462);
                                                            phi_3377_ = _e3433;
                                                            phi_3378_ = _e3435;
                                                        }
                                                        let _e3468 = phi_3372_;
                                                        let _e3470 = phi_3373_;
                                                        let _e3472 = phi_3375_;
                                                        let _e3474 = phi_3376_;
                                                        let _e3476 = phi_3377_;
                                                        let _e3478 = phi_3378_;
                                                        phi_3379_ = _e3468;
                                                        phi_3380_ = _e3470;
                                                        phi_3381_ = (_e3288 - 1u);
                                                        phi_3382_ = select(select(_e3290, false, _e3290), true, _e3352);
                                                        phi_3383_ = _e3472;
                                                        phi_3384_ = _e3474;
                                                        phi_3385_ = _e3476;
                                                        phi_3386_ = _e3478;
                                                    } else {
                                                        phi_3379_ = i32();
                                                        phi_3380_ = i32();
                                                        phi_3381_ = u32();
                                                        phi_3382_ = bool();
                                                        phi_3383_ = f32();
                                                        phi_3384_ = bool();
                                                        phi_3385_ = f32();
                                                        phi_3386_ = type_23();
                                                    }
                                                    let _e3481 = phi_3379_;
                                                    let _e3483 = phi_3380_;
                                                    let _e3485 = phi_3381_;
                                                    let _e3487 = phi_3382_;
                                                    let _e3489 = phi_3383_;
                                                    let _e3491 = phi_3384_;
                                                    let _e3493 = phi_3385_;
                                                    let _e3495 = phi_3386_;
                                                    phi_3148_ = _e3481;
                                                    phi_3151_ = _e3483;
                                                    phi_3153_ = _e3485;
                                                    phi_3155_ = _e3487;
                                                    phi_3157_ = _e3489;
                                                    phi_3159_ = _e3491;
                                                    phi_3161_ = _e3493;
                                                    phi_3163_ = _e3495;
                                                    phi_3387_ = _e3299;
                                                } else {
                                                    phi_3148_ = i32();
                                                    phi_3151_ = i32();
                                                    phi_3153_ = u32();
                                                    phi_3155_ = bool();
                                                    phi_3157_ = f32();
                                                    phi_3159_ = bool();
                                                    phi_3161_ = f32();
                                                    phi_3163_ = type_23();
                                                    phi_3387_ = false;
                                                }
                                                let _e3497 = phi_3148_;
                                                let _e3499 = phi_3151_;
                                                let _e3501 = phi_3153_;
                                                let _e3503 = phi_3155_;
                                                let _e3505 = phi_3157_;
                                                let _e3507 = phi_3159_;
                                                let _e3509 = phi_3161_;
                                                let _e3511 = phi_3163_;
                                                let _e3513 = phi_3387_;
                                                continue;
                                                continuing {
                                                    phi_3147_ = _e3497;
                                                    phi_3150_ = _e3499;
                                                    phi_3152_ = _e3501;
                                                    phi_3154_ = _e3503;
                                                    phi_3156_ = _e3505;
                                                    phi_3158_ = _e3507;
                                                    phi_3160_ = _e3509;
                                                    phi_3162_ = _e3511;
                                                    phi_9160_ = _e3167;
                                                    break if !(_e3513);
                                                }
                                            }
                                            let _e3516 = phi_9160_;
                                            if _e3516 {
                                                break;
                                            }
                                            let _e3518 = local_46;
                                            let _e3520 = local_47;
                                            phi_3389_ = type_25(_e3518, _e3520);
                                        } else {
                                            phi_3389_ = type_25();
                                        }
                                        let _e3523 = phi_3389_;
                                        phi_3391_ = _e3523;
                                        phi_3392_ = select(true, false, _e3192);
                                    } else {
                                        phi_3391_ = type_25();
                                        phi_3392_ = true;
                                    }
                                    let _e3526 = phi_3391_;
                                    let _e3528 = phi_3392_;
                                    if _e3528 {
                                        phi_3397_ = type_25(type_23(0f, 0f, 0f), 1f);
                                    } else {
                                        phi_3397_ = _e3526;
                                    }
                                    let _e3530 = phi_3397_;
                                    phi_3403_ = type_23();
                                    phi_3404_ = type_23(((_e3530.member.member + (_e3169.member * _e3530.member_1)) * _e233.member_1[3]), ((_e3530.member.member_1 + (_e3169.member_1 * _e3530.member_1)) * _e233.member_1[3]), ((_e3530.member.member_2 + (_e3169.member_2 * _e3530.member_1)) * _e233.member_1[3]));
                                }
                                let _e3557 = phi_3403_;
                                let _e3559 = phi_3404_;
                                phi_3405_ = _e3557;
                                phi_3406_ = _e3559;
                            }
                            let _e3561 = phi_3405_;
                            let _e3563 = phi_3406_;
                            if select(_e275, true, _e3053) {
                                phi_3411_ = _e3561;
                            } else {
                                phi_3411_ = _e3563;
                            }
                            let _e3566 = phi_3411_;
                            phi_4442_ = type_23((((_e1993.member + _e2515.member) + _e3046.member) + _e3566.member), (((_e1993.member_1 + _e2515.member_1) + _e3046.member_1) + _e3566.member_1), (((_e1993.member_2 + _e2515.member_2) + _e3046.member_2) + _e3566.member_2));
                            phi_4443_ = type_23();
                        } else {
                            if _e275 {
                                phi_8820_ = false;
                                phi_3677_ = type_25(type_23(0f, 0f, 0f), 1f);
                            } else {
                                let _e642 = (_e115 - _e112);
                                let _e643 = bitcast<i32>(_e88);
                                let _e644 = bitcast<i32>(_e91);
                                let _e645 = (1f / _e292);
                                let _e646 = (1f / _e293);
                                let _e647 = f32(_e643);
                                let _e648 = f32(_e644);
                                if (_e292 == 0f) {
                                    if (_e295 >= 0f) {
                                        phi_7500_ = (_e295 < _e647);
                                    } else {
                                        phi_7500_ = false;
                                    }
                                    let _e673 = phi_7500_;
                                    phi_8743_ = _e642;
                                    phi_8733_ = 0f;
                                    phi_7517_ = _e673;
                                } else {
                                    let _e651 = (-(_e295) * _e645);
                                    let _e653 = ((_e647 - _e295) * _e645);
                                    let _e654 = (_e651 != _e651);
                                    if _e654 {
                                        phi_7528_ = true;
                                    } else {
                                        phi_7528_ = (_e653 <= _e651);
                                    }
                                    let _e657 = phi_7528_;
                                    let _e658 = select(_e651, _e653, _e657);
                                    if _e654 {
                                        phi_7558_ = true;
                                    } else {
                                        phi_7558_ = (_e653 >= _e651);
                                    }
                                    let _e663 = phi_7558_;
                                    let _e664 = select(_e651, _e653, _e663);
                                    if (_e642 != _e642) {
                                        phi_7573_ = true;
                                    } else {
                                        phi_7573_ = (_e664 <= _e642);
                                    }
                                    let _e668 = phi_7573_;
                                    phi_8743_ = select(_e642, _e664, _e668);
                                    phi_8733_ = select(0f, _e658, (_e658 >= 0f));
                                    phi_7517_ = true;
                                }
                                let _e675 = phi_8743_;
                                let _e677 = phi_8733_;
                                let _e679 = phi_7517_;
                                if _e679 {
                                    if (_e293 == 0f) {
                                        if (_e297 >= 0f) {
                                            phi_7587_ = (_e297 < _e648);
                                        } else {
                                            phi_7587_ = false;
                                        }
                                        let _e707 = phi_7587_;
                                        phi_8751_ = _e675;
                                        phi_8745_ = _e677;
                                        phi_7604_ = _e707;
                                    } else {
                                        let _e682 = (-(_e297) * _e646);
                                        let _e684 = ((_e648 - _e297) * _e646);
                                        let _e685 = (_e682 != _e682);
                                        if _e685 {
                                            phi_7615_ = true;
                                        } else {
                                            phi_7615_ = (_e684 <= _e682);
                                        }
                                        let _e688 = phi_7615_;
                                        let _e689 = select(_e682, _e684, _e688);
                                        if (_e677 != _e677) {
                                            phi_7630_ = true;
                                        } else {
                                            phi_7630_ = (_e689 >= _e677);
                                        }
                                        let _e693 = phi_7630_;
                                        if _e685 {
                                            phi_7645_ = true;
                                        } else {
                                            phi_7645_ = (_e684 >= _e682);
                                        }
                                        let _e697 = phi_7645_;
                                        let _e698 = select(_e682, _e684, _e697);
                                        if (_e675 != _e675) {
                                            phi_7660_ = true;
                                        } else {
                                            phi_7660_ = (_e698 <= _e675);
                                        }
                                        let _e702 = phi_7660_;
                                        phi_8751_ = select(_e675, _e698, _e702);
                                        phi_8745_ = select(_e677, _e689, _e693);
                                        phi_7604_ = true;
                                    }
                                    let _e709 = phi_8751_;
                                    let _e711 = phi_8745_;
                                    let _e713 = phi_7604_;
                                    if _e713 {
                                        phi_7476_ = (_e711 < _e709);
                                    } else {
                                        phi_7476_ = bool();
                                    }
                                    let _e716 = phi_7476_;
                                    phi_8757_ = _e709;
                                    phi_8754_ = _e711;
                                    phi_7480_ = _e716;
                                    phi_7481_ = select(true, false, _e713);
                                } else {
                                    phi_8757_ = _e675;
                                    phi_8754_ = _e677;
                                    phi_7480_ = bool();
                                    phi_7481_ = true;
                                }
                                let _e719 = phi_8757_;
                                let _e721 = phi_8754_;
                                let _e723 = phi_7480_;
                                let _e725 = phi_7481_;
                                phi_3435_ = 0i;
                                phi_3438_ = 0i;
                                phi_3440_ = ((4u * bitcast<u32>((_e643 + _e644))) + 16u);
                                phi_3442_ = true;
                                phi_3444_ = _e721;
                                phi_3446_ = select(_e723, false, _e725);
                                phi_3448_ = 1f;
                                phi_3450_ = type_23(0f, 0f, 0f);
                                loop {
                                    let _e732 = phi_3435_;
                                    let _e734 = phi_3438_;
                                    let _e736 = phi_3440_;
                                    let _e738 = phi_3442_;
                                    let _e740 = phi_3444_;
                                    let _e742 = phi_3446_;
                                    let _e744 = phi_3448_;
                                    let _e746 = phi_3450_;
                                    local_14 = _e746;
                                    local_15 = _e744;
                                    if _e742 {
                                        let _e747 = (_e736 > 0u);
                                        if _e747 {
                                            if _e738 {
                                                let _e749 = (_e740 + 0.0005f);
                                                if (_e749 != _e749) {
                                                    phi_7675_ = true;
                                                } else {
                                                    phi_7675_ = (_e719 <= _e749);
                                                }
                                                let _e753 = phi_7675_;
                                                let _e754 = select(_e749, _e719, _e753);
                                                let _e757 = floor((_e295 + (_e292 * _e754)));
                                                let _e764 = select(0i, select(select(i32(_e757), i32(-2147483648), (_e757 < -2147483600f)), 2147483647i, (_e757 > 2147483500f)), (_e757 == _e757));
                                                let _e766 = select(0i, _e764, (0i < _e764));
                                                let _e767 = (_e643 - 1i);
                                                let _e772 = floor((_e297 + (_e293 * _e754)));
                                                let _e779 = select(0i, select(select(i32(_e772), i32(-2147483648), (_e772 < -2147483600f)), 2147483647i, (_e772 > 2147483500f)), (_e772 == _e772));
                                                let _e781 = select(0i, _e779, (0i < _e779));
                                                let _e782 = (_e644 - 1i);
                                                phi_3513_ = select(_e781, _e782, (_e782 < _e781));
                                                phi_3514_ = select(_e766, _e767, (_e767 < _e766));
                                            } else {
                                                phi_3513_ = _e732;
                                                phi_3514_ = _e734;
                                            }
                                            let _e786 = phi_3513_;
                                            let _e788 = phi_3514_;
                                            let _e794 = ((bitcast<u32>(_e786) * bitcast<u32>(_e643)) + bitcast<u32>(_e788));
                                            if (_e794 < _e68) {
                                            } else {
                                                phi_8759_ = true;
                                                break;
                                            }
                                            let _e797 = global_3.member[_e794];
                                            let _e799 = ((_e797 * 0.92f) - 1.5f);
                                            let _e800 = (_e799 > 1f);
                                            if _e800 {
                                                let _e912 = (_e740 + _e799);
                                                phi_3660_ = _e786;
                                                phi_3661_ = _e788;
                                                phi_3663_ = _e912;
                                                phi_3664_ = select(_e742, false, (_e912 >= _e719));
                                                phi_3665_ = _e744;
                                                phi_3666_ = _e746;
                                            } else {
                                                let _e801 = (_e292 > 0f);
                                                if _e801 {
                                                    phi_7698_ = ((f32((_e788 + 1i)) - _e295) * _e645);
                                                } else {
                                                    if (_e292 < 0f) {
                                                        phi_7696_ = ((f32(_e788) - _e295) * _e645);
                                                    } else {
                                                        phi_7696_ = 1000000000000000000000000000000f;
                                                    }
                                                    let _e807 = phi_7696_;
                                                    phi_7698_ = _e807;
                                                }
                                                let _e813 = phi_7698_;
                                                let _e814 = (_e293 > 0f);
                                                if _e814 {
                                                    phi_7717_ = ((f32((_e786 + 1i)) - _e297) * _e646);
                                                } else {
                                                    if (_e293 < 0f) {
                                                        phi_7715_ = ((f32(_e786) - _e297) * _e646);
                                                    } else {
                                                        phi_7715_ = 1000000000000000000000000000000f;
                                                    }
                                                    let _e820 = phi_7715_;
                                                    phi_7717_ = _e820;
                                                }
                                                let _e826 = phi_7717_;
                                                if (_e813 != _e813) {
                                                    phi_7728_ = true;
                                                } else {
                                                    phi_7728_ = (_e826 <= _e813);
                                                }
                                                let _e830 = phi_7728_;
                                                let _e831 = select(_e813, _e826, _e830);
                                                if (_e831 != _e831) {
                                                    phi_7743_ = true;
                                                } else {
                                                    phi_7743_ = (_e719 <= _e831);
                                                }
                                                let _e835 = phi_7743_;
                                                let _e836 = select(_e831, _e719, _e835);
                                                let _e837 = (_e794 < _e65);
                                                if _e837 {
                                                } else {
                                                    phi_8759_ = true;
                                                    break;
                                                }
                                                let _e840 = global_2.member[_e794][3u];
                                                if (_e840 > 0f) {
                                                    if (_e836 > _e740) {
                                                        let _e846 = exp((-(_e840) * (_e836 - _e740)));
                                                        if _e837 {
                                                        } else {
                                                            phi_8759_ = true;
                                                            break;
                                                        }
                                                        let _e850 = global_2.member[_e794][0u];
                                                        let _e853 = global_2.member[_e794][1u];
                                                        let _e856 = global_2.member[_e794][2u];
                                                        let _e857 = ((1f - _e846) * _e744);
                                                        let _e868 = (_e744 * _e846);
                                                        let _e869 = (_e868 < 0.0001f);
                                                        phi_3603_ = select(_e742, false, _e869);
                                                        phi_3604_ = select(_e868, 0f, _e869);
                                                        phi_3605_ = type_23((_e746.member + (_e850 * _e857)), (_e746.member_1 + (_e853 * _e857)), (_e746.member_2 + (_e856 * _e857)));
                                                    } else {
                                                        phi_3603_ = _e742;
                                                        phi_3604_ = _e744;
                                                        phi_3605_ = _e746;
                                                    }
                                                    let _e873 = phi_3603_;
                                                    let _e875 = phi_3604_;
                                                    let _e877 = phi_3605_;
                                                    phi_3606_ = _e873;
                                                    phi_3607_ = _e875;
                                                    phi_3608_ = _e877;
                                                } else {
                                                    phi_3606_ = _e742;
                                                    phi_3607_ = _e744;
                                                    phi_3608_ = _e746;
                                                }
                                                let _e879 = phi_3606_;
                                                let _e881 = phi_3607_;
                                                let _e883 = phi_3608_;
                                                if (_e740 != _e740) {
                                                    phi_7782_ = true;
                                                } else {
                                                    phi_7782_ = (_e836 >= _e740);
                                                }
                                                let _e889 = phi_7782_;
                                                if (_e813 <= _e826) {
                                                    phi_3625_ = (_e788 + select(-1i, 1i, _e801));
                                                } else {
                                                    phi_3625_ = _e788;
                                                }
                                                let _e895 = phi_3625_;
                                                if (_e826 <= _e813) {
                                                    phi_3636_ = (_e786 + select(-1i, 1i, _e814));
                                                } else {
                                                    phi_3636_ = _e786;
                                                }
                                                let _e900 = phi_3636_;
                                                if (_e895 < 0i) {
                                                    phi_3655_ = true;
                                                } else {
                                                    if (_e900 < 0i) {
                                                        phi_3654_ = true;
                                                    } else {
                                                        if (_e895 >= _e643) {
                                                            phi_3653_ = true;
                                                        } else {
                                                            phi_3653_ = (_e900 >= _e644);
                                                        }
                                                        let _e906 = phi_3653_;
                                                        phi_3654_ = _e906;
                                                    }
                                                    let _e908 = phi_3654_;
                                                    phi_3655_ = _e908;
                                                }
                                                let _e910 = phi_3655_;
                                                phi_3660_ = _e900;
                                                phi_3661_ = _e895;
                                                phi_3663_ = select(_e740, _e836, _e889);
                                                phi_3664_ = select(select(_e879, false, (_e836 >= _e719)), false, _e910);
                                                phi_3665_ = _e881;
                                                phi_3666_ = _e883;
                                            }
                                            let _e916 = phi_3660_;
                                            let _e918 = phi_3661_;
                                            let _e920 = phi_3663_;
                                            let _e922 = phi_3664_;
                                            let _e924 = phi_3665_;
                                            let _e926 = phi_3666_;
                                            phi_3667_ = _e916;
                                            phi_3668_ = _e918;
                                            phi_3669_ = (_e736 - 1u);
                                            phi_3670_ = select(select(_e738, false, _e738), true, _e800);
                                            phi_3671_ = _e920;
                                            phi_3672_ = _e922;
                                            phi_3673_ = _e924;
                                            phi_3674_ = _e926;
                                        } else {
                                            phi_3667_ = i32();
                                            phi_3668_ = i32();
                                            phi_3669_ = u32();
                                            phi_3670_ = bool();
                                            phi_3671_ = f32();
                                            phi_3672_ = bool();
                                            phi_3673_ = f32();
                                            phi_3674_ = type_23();
                                        }
                                        let _e929 = phi_3667_;
                                        let _e931 = phi_3668_;
                                        let _e933 = phi_3669_;
                                        let _e935 = phi_3670_;
                                        let _e937 = phi_3671_;
                                        let _e939 = phi_3672_;
                                        let _e941 = phi_3673_;
                                        let _e943 = phi_3674_;
                                        phi_3436_ = _e929;
                                        phi_3439_ = _e931;
                                        phi_3441_ = _e933;
                                        phi_3443_ = _e935;
                                        phi_3445_ = _e937;
                                        phi_3447_ = _e939;
                                        phi_3449_ = _e941;
                                        phi_3451_ = _e943;
                                        phi_3675_ = _e747;
                                    } else {
                                        phi_3436_ = i32();
                                        phi_3439_ = i32();
                                        phi_3441_ = u32();
                                        phi_3443_ = bool();
                                        phi_3445_ = f32();
                                        phi_3447_ = bool();
                                        phi_3449_ = f32();
                                        phi_3451_ = type_23();
                                        phi_3675_ = false;
                                    }
                                    let _e945 = phi_3436_;
                                    let _e947 = phi_3439_;
                                    let _e949 = phi_3441_;
                                    let _e951 = phi_3443_;
                                    let _e953 = phi_3445_;
                                    let _e955 = phi_3447_;
                                    let _e957 = phi_3449_;
                                    let _e959 = phi_3451_;
                                    let _e961 = phi_3675_;
                                    continue;
                                    continuing {
                                        phi_3435_ = _e945;
                                        phi_3438_ = _e947;
                                        phi_3440_ = _e949;
                                        phi_3442_ = _e951;
                                        phi_3444_ = _e953;
                                        phi_3446_ = _e955;
                                        phi_3448_ = _e957;
                                        phi_3450_ = _e959;
                                        phi_8759_ = false;
                                        break if !(_e961);
                                    }
                                }
                                let _e964 = phi_8759_;
                                if _e964 {
                                    break;
                                }
                                let _e966 = local_14;
                                let _e968 = local_15;
                                phi_8820_ = _e964;
                                phi_3677_ = type_25(_e966, _e968);
                            }
                            let _e971 = phi_8820_;
                            let _e973 = phi_3677_;
                            if (_e973.member_1 <= 0f) {
                                phi_4441_ = _e973.member;
                            } else {
                                let _e978 = ((_e233.member[0] * _e641) + _e286);
                                let _e979 = (_e100 == 0u);
                                if _e979 {
                                    break;
                                }
                                let _e980 = (_e97 / _e100);
                                let _e981 = (_e980 == 0u);
                                if _e981 {
                                    break;
                                }
                                if _e981 {
                                    break;
                                }
                                let _e986 = (((_e978 / _e980) * _e97) + ((_e978 % _e980) * _e100));
                                let _e987 = (_e100 == 4u);
                                if _e987 {
                                    if (_e986 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1036 = global_4.member[_e986][0u];
                                    let _e1039 = global_4.member[_e986][1u];
                                    let _e1042 = global_4.member[_e986][2u];
                                    let _e1043 = (_e986 + 1u);
                                    if (_e1043 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1047 = global_4.member[_e1043][0u];
                                    let _e1050 = global_4.member[_e1043][1u];
                                    let _e1053 = global_4.member[_e1043][2u];
                                    let _e1057 = (_e986 + 2u);
                                    if (_e1057 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1061 = global_4.member[_e1057][0u];
                                    let _e1064 = global_4.member[_e1057][1u];
                                    let _e1067 = global_4.member[_e1057][2u];
                                    let _e1071 = (_e986 + 3u);
                                    if (_e1071 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1075 = global_4.member[_e1071][0u];
                                    let _e1078 = global_4.member[_e1071][1u];
                                    let _e1081 = global_4.member[_e1071][2u];
                                    phi_8824_ = _e971;
                                    phi_3862_ = type_23(((((_e1036 + _e1047) + _e1061) + _e1075) * 0.25f), ((((_e1039 + _e1050) + _e1064) + _e1078) * 0.25f), ((((_e1042 + _e1053) + _e1067) + _e1081) * 0.25f));
                                } else {
                                    phi_3821_ = 0u;
                                    phi_3824_ = type_23(0f, 0f, 0f);
                                    loop {
                                        let _e989 = phi_3821_;
                                        let _e991 = phi_3824_;
                                        local_16 = _e991;
                                        local_17 = _e991;
                                        local_18 = _e991;
                                        let _e992 = (_e989 < _e100);
                                        if _e992 {
                                            let _e993 = (_e986 + _e989);
                                            if (_e993 < _e71) {
                                            } else {
                                                phi_8817_ = true;
                                                break;
                                            }
                                            let _e997 = global_4.member[_e993][0u];
                                            let _e1000 = global_4.member[_e993][1u];
                                            let _e1003 = global_4.member[_e993][2u];
                                            phi_3822_ = (_e989 + 1u);
                                            phi_3825_ = type_23((_e991.member + _e997), (_e991.member_1 + _e1000), (_e991.member_2 + _e1003));
                                        } else {
                                            phi_3822_ = u32();
                                            phi_3825_ = type_23();
                                        }
                                        let _e1013 = phi_3822_;
                                        let _e1015 = phi_3825_;
                                        continue;
                                        continuing {
                                            phi_3821_ = _e1013;
                                            phi_3824_ = _e1015;
                                            phi_8817_ = _e971;
                                            break if !(_e992);
                                        }
                                    }
                                    let _e1018 = phi_8817_;
                                    if _e1018 {
                                        break;
                                    }
                                    let _e1019 = f32(_e100);
                                    let _e1021 = local_16;
                                    let _e1025 = local_17;
                                    let _e1029 = local_18;
                                    phi_8824_ = _e1018;
                                    phi_3862_ = type_23((_e1021.member / _e1019), (_e1025.member_1 / _e1019), (_e1029.member_2 / _e1019));
                                }
                                let _e1090 = phi_8824_;
                                let _e1092 = phi_3862_;
                                let _e1100 = ((_e233.member[1] * _e641) + _e286);
                                if _e979 {
                                    break;
                                }
                                if _e981 {
                                    break;
                                }
                                if _e981 {
                                    break;
                                }
                                let _e1105 = (((_e1100 / _e980) * _e97) + ((_e1100 % _e980) * _e100));
                                if _e987 {
                                    if (_e1105 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1154 = global_4.member[_e1105][0u];
                                    let _e1157 = global_4.member[_e1105][1u];
                                    let _e1160 = global_4.member[_e1105][2u];
                                    let _e1161 = (_e1105 + 1u);
                                    if (_e1161 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1165 = global_4.member[_e1161][0u];
                                    let _e1168 = global_4.member[_e1161][1u];
                                    let _e1171 = global_4.member[_e1161][2u];
                                    let _e1175 = (_e1105 + 2u);
                                    if (_e1175 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1179 = global_4.member[_e1175][0u];
                                    let _e1182 = global_4.member[_e1175][1u];
                                    let _e1185 = global_4.member[_e1175][2u];
                                    let _e1189 = (_e1105 + 3u);
                                    if (_e1189 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1193 = global_4.member[_e1189][0u];
                                    let _e1196 = global_4.member[_e1189][1u];
                                    let _e1199 = global_4.member[_e1189][2u];
                                    phi_8828_ = _e1090;
                                    phi_4050_ = type_23(((((_e1154 + _e1165) + _e1179) + _e1193) * 0.25f), ((((_e1157 + _e1168) + _e1182) + _e1196) * 0.25f), ((((_e1160 + _e1171) + _e1185) + _e1199) * 0.25f));
                                } else {
                                    phi_4009_ = 0u;
                                    phi_4012_ = type_23(0f, 0f, 0f);
                                    loop {
                                        let _e1107 = phi_4009_;
                                        let _e1109 = phi_4012_;
                                        local_19 = _e1109;
                                        local_20 = _e1109;
                                        local_21 = _e1109;
                                        let _e1110 = (_e1107 < _e100);
                                        if _e1110 {
                                            let _e1111 = (_e1105 + _e1107);
                                            if (_e1111 < _e71) {
                                            } else {
                                                phi_8821_ = true;
                                                break;
                                            }
                                            let _e1115 = global_4.member[_e1111][0u];
                                            let _e1118 = global_4.member[_e1111][1u];
                                            let _e1121 = global_4.member[_e1111][2u];
                                            phi_4010_ = (_e1107 + 1u);
                                            phi_4013_ = type_23((_e1109.member + _e1115), (_e1109.member_1 + _e1118), (_e1109.member_2 + _e1121));
                                        } else {
                                            phi_4010_ = u32();
                                            phi_4013_ = type_23();
                                        }
                                        let _e1131 = phi_4010_;
                                        let _e1133 = phi_4013_;
                                        continue;
                                        continuing {
                                            phi_4009_ = _e1131;
                                            phi_4012_ = _e1133;
                                            phi_8821_ = _e1090;
                                            break if !(_e1110);
                                        }
                                    }
                                    let _e1136 = phi_8821_;
                                    if _e1136 {
                                        break;
                                    }
                                    let _e1137 = f32(_e100);
                                    let _e1139 = local_19;
                                    let _e1143 = local_20;
                                    let _e1147 = local_21;
                                    phi_8828_ = _e1136;
                                    phi_4050_ = type_23((_e1139.member / _e1137), (_e1143.member_1 / _e1137), (_e1147.member_2 / _e1137));
                                }
                                let _e1208 = phi_8828_;
                                let _e1210 = phi_4050_;
                                let _e1221 = ((_e233.member[2] * _e641) + _e286);
                                if _e979 {
                                    break;
                                }
                                if _e981 {
                                    break;
                                }
                                if _e981 {
                                    break;
                                }
                                let _e1226 = (((_e1221 / _e980) * _e97) + ((_e1221 % _e980) * _e100));
                                if _e987 {
                                    if (_e1226 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1275 = global_4.member[_e1226][0u];
                                    let _e1278 = global_4.member[_e1226][1u];
                                    let _e1281 = global_4.member[_e1226][2u];
                                    let _e1282 = (_e1226 + 1u);
                                    if (_e1282 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1286 = global_4.member[_e1282][0u];
                                    let _e1289 = global_4.member[_e1282][1u];
                                    let _e1292 = global_4.member[_e1282][2u];
                                    let _e1296 = (_e1226 + 2u);
                                    if (_e1296 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1300 = global_4.member[_e1296][0u];
                                    let _e1303 = global_4.member[_e1296][1u];
                                    let _e1306 = global_4.member[_e1296][2u];
                                    let _e1310 = (_e1226 + 3u);
                                    if (_e1310 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1314 = global_4.member[_e1310][0u];
                                    let _e1317 = global_4.member[_e1310][1u];
                                    let _e1320 = global_4.member[_e1310][2u];
                                    phi_8832_ = _e1208;
                                    phi_4239_ = type_23(((((_e1275 + _e1286) + _e1300) + _e1314) * 0.25f), ((((_e1278 + _e1289) + _e1303) + _e1317) * 0.25f), ((((_e1281 + _e1292) + _e1306) + _e1320) * 0.25f));
                                } else {
                                    phi_4198_ = 0u;
                                    phi_4201_ = type_23(0f, 0f, 0f);
                                    loop {
                                        let _e1228 = phi_4198_;
                                        let _e1230 = phi_4201_;
                                        local_22 = _e1230;
                                        local_23 = _e1230;
                                        local_24 = _e1230;
                                        let _e1231 = (_e1228 < _e100);
                                        if _e1231 {
                                            let _e1232 = (_e1226 + _e1228);
                                            if (_e1232 < _e71) {
                                            } else {
                                                phi_8825_ = true;
                                                break;
                                            }
                                            let _e1236 = global_4.member[_e1232][0u];
                                            let _e1239 = global_4.member[_e1232][1u];
                                            let _e1242 = global_4.member[_e1232][2u];
                                            phi_4199_ = (_e1228 + 1u);
                                            phi_4202_ = type_23((_e1230.member + _e1236), (_e1230.member_1 + _e1239), (_e1230.member_2 + _e1242));
                                        } else {
                                            phi_4199_ = u32();
                                            phi_4202_ = type_23();
                                        }
                                        let _e1252 = phi_4199_;
                                        let _e1254 = phi_4202_;
                                        continue;
                                        continuing {
                                            phi_4198_ = _e1252;
                                            phi_4201_ = _e1254;
                                            phi_8825_ = _e1208;
                                            break if !(_e1231);
                                        }
                                    }
                                    let _e1257 = phi_8825_;
                                    if _e1257 {
                                        break;
                                    }
                                    let _e1258 = f32(_e100);
                                    let _e1260 = local_22;
                                    let _e1264 = local_23;
                                    let _e1268 = local_24;
                                    phi_8832_ = _e1257;
                                    phi_4239_ = type_23((_e1260.member / _e1258), (_e1264.member_1 / _e1258), (_e1268.member_2 / _e1258));
                                }
                                let _e1329 = phi_8832_;
                                let _e1331 = phi_4239_;
                                let _e1342 = ((_e233.member[3] * _e641) + _e286);
                                if _e979 {
                                    break;
                                }
                                if _e981 {
                                    break;
                                }
                                if _e981 {
                                    break;
                                }
                                let _e1347 = (((_e1342 / _e980) * _e97) + ((_e1342 % _e980) * _e100));
                                if _e987 {
                                    if (_e1347 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1396 = global_4.member[_e1347][0u];
                                    let _e1399 = global_4.member[_e1347][1u];
                                    let _e1402 = global_4.member[_e1347][2u];
                                    let _e1403 = (_e1347 + 1u);
                                    if (_e1403 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1407 = global_4.member[_e1403][0u];
                                    let _e1410 = global_4.member[_e1403][1u];
                                    let _e1413 = global_4.member[_e1403][2u];
                                    let _e1417 = (_e1347 + 2u);
                                    if (_e1417 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1421 = global_4.member[_e1417][0u];
                                    let _e1424 = global_4.member[_e1417][1u];
                                    let _e1427 = global_4.member[_e1417][2u];
                                    let _e1431 = (_e1347 + 3u);
                                    if (_e1431 < _e71) {
                                    } else {
                                        break;
                                    }
                                    let _e1435 = global_4.member[_e1431][0u];
                                    let _e1438 = global_4.member[_e1431][1u];
                                    let _e1441 = global_4.member[_e1431][2u];
                                    phi_4428_ = type_23(((((_e1396 + _e1407) + _e1421) + _e1435) * 0.25f), ((((_e1399 + _e1410) + _e1424) + _e1438) * 0.25f), ((((_e1402 + _e1413) + _e1427) + _e1441) * 0.25f));
                                } else {
                                    phi_4387_ = 0u;
                                    phi_4390_ = type_23(0f, 0f, 0f);
                                    loop {
                                        let _e1349 = phi_4387_;
                                        let _e1351 = phi_4390_;
                                        local_25 = _e1351;
                                        local_26 = _e1351;
                                        local_27 = _e1351;
                                        let _e1352 = (_e1349 < _e100);
                                        if _e1352 {
                                            let _e1353 = (_e1347 + _e1349);
                                            if (_e1353 < _e71) {
                                            } else {
                                                phi_8829_ = true;
                                                break;
                                            }
                                            let _e1357 = global_4.member[_e1353][0u];
                                            let _e1360 = global_4.member[_e1353][1u];
                                            let _e1363 = global_4.member[_e1353][2u];
                                            phi_4388_ = (_e1349 + 1u);
                                            phi_4391_ = type_23((_e1351.member + _e1357), (_e1351.member_1 + _e1360), (_e1351.member_2 + _e1363));
                                        } else {
                                            phi_4388_ = u32();
                                            phi_4391_ = type_23();
                                        }
                                        let _e1373 = phi_4388_;
                                        let _e1375 = phi_4391_;
                                        continue;
                                        continuing {
                                            phi_4387_ = _e1373;
                                            phi_4390_ = _e1375;
                                            phi_8829_ = _e1329;
                                            break if !(_e1352);
                                        }
                                    }
                                    let _e1378 = phi_8829_;
                                    if _e1378 {
                                        break;
                                    }
                                    let _e1379 = f32(_e100);
                                    let _e1381 = local_25;
                                    let _e1385 = local_26;
                                    let _e1389 = local_27;
                                    phi_4428_ = type_23((_e1381.member / _e1379), (_e1385.member_1 / _e1379), (_e1389.member_2 / _e1379));
                                }
                                let _e1450 = phi_4428_;
                                phi_4441_ = type_23((_e973.member.member + (((((_e1092.member * _e233.member_1[0]) + (_e1210.member * _e233.member_1[1])) + (_e1331.member * _e233.member_1[2])) + (_e1450.member * _e233.member_1[3])) * _e973.member_1)), (_e973.member.member_1 + (((((_e1092.member_1 * _e233.member_1[0]) + (_e1210.member_1 * _e233.member_1[1])) + (_e1331.member_1 * _e233.member_1[2])) + (_e1450.member_1 * _e233.member_1[3])) * _e973.member_1)), (_e973.member.member_2 + (((((_e1092.member_2 * _e233.member_1[0]) + (_e1210.member_2 * _e233.member_1[1])) + (_e1331.member_2 * _e233.member_1[2])) + (_e1450.member_2 * _e233.member_1[3])) * _e973.member_1)));
                            }
                            let _e1471 = phi_4441_;
                            phi_4442_ = type_23();
                            phi_4443_ = _e1471;
                        }
                        let _e3575 = phi_4442_;
                        let _e3577 = phi_4443_;
                        phi_4714_ = _e3575;
                        phi_4715_ = _e3577;
                        phi_4716_ = select(true, false, _e138);
                    } else {
                        if _e275 {
                            phi_4709_ = type_25(type_23(0f, 0f, 0f), 1f);
                        } else {
                            let _e298 = (_e115 - _e112);
                            let _e299 = bitcast<i32>(_e88);
                            let _e300 = bitcast<i32>(_e91);
                            let _e301 = (1f / _e292);
                            let _e302 = (1f / _e293);
                            let _e303 = f32(_e299);
                            let _e304 = f32(_e300);
                            if (_e292 == 0f) {
                                if (_e295 >= 0f) {
                                    phi_8256_ = (_e295 < _e303);
                                } else {
                                    phi_8256_ = false;
                                }
                                let _e329 = phi_8256_;
                                phi_8638_ = _e298;
                                phi_8628_ = 0f;
                                phi_8273_ = _e329;
                            } else {
                                let _e307 = (-(_e295) * _e301);
                                let _e309 = ((_e303 - _e295) * _e301);
                                let _e310 = (_e307 != _e307);
                                if _e310 {
                                    phi_8284_ = true;
                                } else {
                                    phi_8284_ = (_e309 <= _e307);
                                }
                                let _e313 = phi_8284_;
                                let _e314 = select(_e307, _e309, _e313);
                                if _e310 {
                                    phi_8314_ = true;
                                } else {
                                    phi_8314_ = (_e309 >= _e307);
                                }
                                let _e319 = phi_8314_;
                                let _e320 = select(_e307, _e309, _e319);
                                if (_e298 != _e298) {
                                    phi_8329_ = true;
                                } else {
                                    phi_8329_ = (_e320 <= _e298);
                                }
                                let _e324 = phi_8329_;
                                phi_8638_ = select(_e298, _e320, _e324);
                                phi_8628_ = select(0f, _e314, (_e314 >= 0f));
                                phi_8273_ = true;
                            }
                            let _e331 = phi_8638_;
                            let _e333 = phi_8628_;
                            let _e335 = phi_8273_;
                            if _e335 {
                                if (_e293 == 0f) {
                                    if (_e297 >= 0f) {
                                        phi_8343_ = (_e297 < _e304);
                                    } else {
                                        phi_8343_ = false;
                                    }
                                    let _e363 = phi_8343_;
                                    phi_8646_ = _e331;
                                    phi_8640_ = _e333;
                                    phi_8360_ = _e363;
                                } else {
                                    let _e338 = (-(_e297) * _e302);
                                    let _e340 = ((_e304 - _e297) * _e302);
                                    let _e341 = (_e338 != _e338);
                                    if _e341 {
                                        phi_8371_ = true;
                                    } else {
                                        phi_8371_ = (_e340 <= _e338);
                                    }
                                    let _e344 = phi_8371_;
                                    let _e345 = select(_e338, _e340, _e344);
                                    if (_e333 != _e333) {
                                        phi_8386_ = true;
                                    } else {
                                        phi_8386_ = (_e345 >= _e333);
                                    }
                                    let _e349 = phi_8386_;
                                    if _e341 {
                                        phi_8401_ = true;
                                    } else {
                                        phi_8401_ = (_e340 >= _e338);
                                    }
                                    let _e353 = phi_8401_;
                                    let _e354 = select(_e338, _e340, _e353);
                                    if (_e331 != _e331) {
                                        phi_8416_ = true;
                                    } else {
                                        phi_8416_ = (_e354 <= _e331);
                                    }
                                    let _e358 = phi_8416_;
                                    phi_8646_ = select(_e331, _e354, _e358);
                                    phi_8640_ = select(_e333, _e345, _e349);
                                    phi_8360_ = true;
                                }
                                let _e365 = phi_8646_;
                                let _e367 = phi_8640_;
                                let _e369 = phi_8360_;
                                if _e369 {
                                    phi_8232_ = (_e367 < _e365);
                                } else {
                                    phi_8232_ = bool();
                                }
                                let _e372 = phi_8232_;
                                phi_8652_ = _e365;
                                phi_8649_ = _e367;
                                phi_8236_ = _e372;
                                phi_8237_ = select(true, false, _e369);
                            } else {
                                phi_8652_ = _e331;
                                phi_8649_ = _e333;
                                phi_8236_ = bool();
                                phi_8237_ = true;
                            }
                            let _e375 = phi_8652_;
                            let _e377 = phi_8649_;
                            let _e379 = phi_8236_;
                            let _e381 = phi_8237_;
                            phi_4467_ = 0i;
                            phi_4470_ = 0i;
                            phi_4472_ = ((4u * bitcast<u32>((_e299 + _e300))) + 16u);
                            phi_4474_ = true;
                            phi_4476_ = _e377;
                            phi_4478_ = select(_e379, false, _e381);
                            phi_4480_ = 1f;
                            phi_4482_ = type_23(0f, 0f, 0f);
                            loop {
                                let _e388 = phi_4467_;
                                let _e390 = phi_4470_;
                                let _e392 = phi_4472_;
                                let _e394 = phi_4474_;
                                let _e396 = phi_4476_;
                                let _e398 = phi_4478_;
                                let _e400 = phi_4480_;
                                let _e402 = phi_4482_;
                                local_12 = _e402;
                                local_13 = _e400;
                                if _e398 {
                                    let _e403 = (_e392 > 0u);
                                    if _e403 {
                                        if _e394 {
                                            let _e405 = (_e396 + 0.0005f);
                                            if (_e405 != _e405) {
                                                phi_8431_ = true;
                                            } else {
                                                phi_8431_ = (_e375 <= _e405);
                                            }
                                            let _e409 = phi_8431_;
                                            let _e410 = select(_e405, _e375, _e409);
                                            let _e413 = floor((_e295 + (_e292 * _e410)));
                                            let _e420 = select(0i, select(select(i32(_e413), i32(-2147483648), (_e413 < -2147483600f)), 2147483647i, (_e413 > 2147483500f)), (_e413 == _e413));
                                            let _e422 = select(0i, _e420, (0i < _e420));
                                            let _e423 = (_e299 - 1i);
                                            let _e428 = floor((_e297 + (_e293 * _e410)));
                                            let _e435 = select(0i, select(select(i32(_e428), i32(-2147483648), (_e428 < -2147483600f)), 2147483647i, (_e428 > 2147483500f)), (_e428 == _e428));
                                            let _e437 = select(0i, _e435, (0i < _e435));
                                            let _e438 = (_e300 - 1i);
                                            phi_4545_ = select(_e437, _e438, (_e438 < _e437));
                                            phi_4546_ = select(_e422, _e423, (_e423 < _e422));
                                        } else {
                                            phi_4545_ = _e388;
                                            phi_4546_ = _e390;
                                        }
                                        let _e442 = phi_4545_;
                                        let _e444 = phi_4546_;
                                        let _e450 = ((bitcast<u32>(_e442) * bitcast<u32>(_e299)) + bitcast<u32>(_e444));
                                        if (_e450 < _e68) {
                                        } else {
                                            phi_8654_ = true;
                                            break;
                                        }
                                        let _e453 = global_3.member[_e450];
                                        let _e455 = ((_e453 * 0.92f) - 1.5f);
                                        let _e456 = (_e455 > 1f);
                                        if _e456 {
                                            let _e568 = (_e396 + _e455);
                                            phi_4692_ = _e442;
                                            phi_4693_ = _e444;
                                            phi_4695_ = _e568;
                                            phi_4696_ = select(_e398, false, (_e568 >= _e375));
                                            phi_4697_ = _e400;
                                            phi_4698_ = _e402;
                                        } else {
                                            let _e457 = (_e292 > 0f);
                                            if _e457 {
                                                phi_8454_ = ((f32((_e444 + 1i)) - _e295) * _e301);
                                            } else {
                                                if (_e292 < 0f) {
                                                    phi_8452_ = ((f32(_e444) - _e295) * _e301);
                                                } else {
                                                    phi_8452_ = 1000000000000000000000000000000f;
                                                }
                                                let _e463 = phi_8452_;
                                                phi_8454_ = _e463;
                                            }
                                            let _e469 = phi_8454_;
                                            let _e470 = (_e293 > 0f);
                                            if _e470 {
                                                phi_8473_ = ((f32((_e442 + 1i)) - _e297) * _e302);
                                            } else {
                                                if (_e293 < 0f) {
                                                    phi_8471_ = ((f32(_e442) - _e297) * _e302);
                                                } else {
                                                    phi_8471_ = 1000000000000000000000000000000f;
                                                }
                                                let _e476 = phi_8471_;
                                                phi_8473_ = _e476;
                                            }
                                            let _e482 = phi_8473_;
                                            if (_e469 != _e469) {
                                                phi_8484_ = true;
                                            } else {
                                                phi_8484_ = (_e482 <= _e469);
                                            }
                                            let _e486 = phi_8484_;
                                            let _e487 = select(_e469, _e482, _e486);
                                            if (_e487 != _e487) {
                                                phi_8499_ = true;
                                            } else {
                                                phi_8499_ = (_e375 <= _e487);
                                            }
                                            let _e491 = phi_8499_;
                                            let _e492 = select(_e487, _e375, _e491);
                                            let _e493 = (_e450 < _e65);
                                            if _e493 {
                                            } else {
                                                phi_8654_ = true;
                                                break;
                                            }
                                            let _e496 = global_2.member[_e450][3u];
                                            if (_e496 > 0f) {
                                                if (_e492 > _e396) {
                                                    let _e502 = exp((-(_e496) * (_e492 - _e396)));
                                                    if _e493 {
                                                    } else {
                                                        phi_8654_ = true;
                                                        break;
                                                    }
                                                    let _e506 = global_2.member[_e450][0u];
                                                    let _e509 = global_2.member[_e450][1u];
                                                    let _e512 = global_2.member[_e450][2u];
                                                    let _e513 = ((1f - _e502) * _e400);
                                                    let _e524 = (_e400 * _e502);
                                                    let _e525 = (_e524 < 0.0001f);
                                                    phi_4635_ = select(_e398, false, _e525);
                                                    phi_4636_ = select(_e524, 0f, _e525);
                                                    phi_4637_ = type_23((_e402.member + (_e506 * _e513)), (_e402.member_1 + (_e509 * _e513)), (_e402.member_2 + (_e512 * _e513)));
                                                } else {
                                                    phi_4635_ = _e398;
                                                    phi_4636_ = _e400;
                                                    phi_4637_ = _e402;
                                                }
                                                let _e529 = phi_4635_;
                                                let _e531 = phi_4636_;
                                                let _e533 = phi_4637_;
                                                phi_4638_ = _e529;
                                                phi_4639_ = _e531;
                                                phi_4640_ = _e533;
                                            } else {
                                                phi_4638_ = _e398;
                                                phi_4639_ = _e400;
                                                phi_4640_ = _e402;
                                            }
                                            let _e535 = phi_4638_;
                                            let _e537 = phi_4639_;
                                            let _e539 = phi_4640_;
                                            if (_e396 != _e396) {
                                                phi_8538_ = true;
                                            } else {
                                                phi_8538_ = (_e492 >= _e396);
                                            }
                                            let _e545 = phi_8538_;
                                            if (_e469 <= _e482) {
                                                phi_4657_ = (_e444 + select(-1i, 1i, _e457));
                                            } else {
                                                phi_4657_ = _e444;
                                            }
                                            let _e551 = phi_4657_;
                                            if (_e482 <= _e469) {
                                                phi_4668_ = (_e442 + select(-1i, 1i, _e470));
                                            } else {
                                                phi_4668_ = _e442;
                                            }
                                            let _e556 = phi_4668_;
                                            if (_e551 < 0i) {
                                                phi_4687_ = true;
                                            } else {
                                                if (_e556 < 0i) {
                                                    phi_4686_ = true;
                                                } else {
                                                    if (_e551 >= _e299) {
                                                        phi_4685_ = true;
                                                    } else {
                                                        phi_4685_ = (_e556 >= _e300);
                                                    }
                                                    let _e562 = phi_4685_;
                                                    phi_4686_ = _e562;
                                                }
                                                let _e564 = phi_4686_;
                                                phi_4687_ = _e564;
                                            }
                                            let _e566 = phi_4687_;
                                            phi_4692_ = _e556;
                                            phi_4693_ = _e551;
                                            phi_4695_ = select(_e396, _e492, _e545);
                                            phi_4696_ = select(select(_e535, false, (_e492 >= _e375)), false, _e566);
                                            phi_4697_ = _e537;
                                            phi_4698_ = _e539;
                                        }
                                        let _e572 = phi_4692_;
                                        let _e574 = phi_4693_;
                                        let _e576 = phi_4695_;
                                        let _e578 = phi_4696_;
                                        let _e580 = phi_4697_;
                                        let _e582 = phi_4698_;
                                        phi_4699_ = _e572;
                                        phi_4700_ = _e574;
                                        phi_4701_ = (_e392 - 1u);
                                        phi_4702_ = select(select(_e394, false, _e394), true, _e456);
                                        phi_4703_ = _e576;
                                        phi_4704_ = _e578;
                                        phi_4705_ = _e580;
                                        phi_4706_ = _e582;
                                    } else {
                                        phi_4699_ = i32();
                                        phi_4700_ = i32();
                                        phi_4701_ = u32();
                                        phi_4702_ = bool();
                                        phi_4703_ = f32();
                                        phi_4704_ = bool();
                                        phi_4705_ = f32();
                                        phi_4706_ = type_23();
                                    }
                                    let _e585 = phi_4699_;
                                    let _e587 = phi_4700_;
                                    let _e589 = phi_4701_;
                                    let _e591 = phi_4702_;
                                    let _e593 = phi_4703_;
                                    let _e595 = phi_4704_;
                                    let _e597 = phi_4705_;
                                    let _e599 = phi_4706_;
                                    phi_4468_ = _e585;
                                    phi_4471_ = _e587;
                                    phi_4473_ = _e589;
                                    phi_4475_ = _e591;
                                    phi_4477_ = _e593;
                                    phi_4479_ = _e595;
                                    phi_4481_ = _e597;
                                    phi_4483_ = _e599;
                                    phi_4707_ = _e403;
                                } else {
                                    phi_4468_ = i32();
                                    phi_4471_ = i32();
                                    phi_4473_ = u32();
                                    phi_4475_ = bool();
                                    phi_4477_ = f32();
                                    phi_4479_ = bool();
                                    phi_4481_ = f32();
                                    phi_4483_ = type_23();
                                    phi_4707_ = false;
                                }
                                let _e601 = phi_4468_;
                                let _e603 = phi_4471_;
                                let _e605 = phi_4473_;
                                let _e607 = phi_4475_;
                                let _e609 = phi_4477_;
                                let _e611 = phi_4479_;
                                let _e613 = phi_4481_;
                                let _e615 = phi_4483_;
                                let _e617 = phi_4707_;
                                continue;
                                continuing {
                                    phi_4467_ = _e601;
                                    phi_4470_ = _e603;
                                    phi_4472_ = _e605;
                                    phi_4474_ = _e607;
                                    phi_4476_ = _e609;
                                    phi_4478_ = _e611;
                                    phi_4480_ = _e613;
                                    phi_4482_ = _e615;
                                    phi_8654_ = false;
                                    break if !(_e617);
                                }
                            }
                            let _e620 = phi_8654_;
                            if _e620 {
                                break;
                            }
                            let _e622 = local_12;
                            let _e624 = local_13;
                            phi_4709_ = type_25(_e622, _e624);
                        }
                        let _e627 = phi_4709_;
                        phi_4714_ = type_23();
                        phi_4715_ = type_23((_e627.member.member + (_e141 * _e627.member_1)), (_e627.member.member_1 + (_e144 * _e627.member_1)), (_e627.member.member_2 + (_e147 * _e627.member_1)));
                        phi_4716_ = true;
                    }
                    let _e3580 = phi_4714_;
                    let _e3582 = phi_4715_;
                    let _e3584 = phi_4716_;
                    if _e3584 {
                        phi_4720_ = _e3582;
                    } else {
                        phi_4720_ = _e3580;
                    }
                    let _e3586 = phi_4720_;
                    if (_e80 < arrayLength((&global_5.member))) {
                    } else {
                        break;
                    }
                    global_5.member[_e80] = vec4<f32>(_e3586.member, _e3586.member_1, _e3586.member_2, 1f);
                }
            }
            break;
        }
    }
    return;
}

@compute @workgroup_size(8, 8, 1) 
fn spread(@builtin(global_invocation_id) param: vec3<u32>) {
    global = param;
    function_();
}

@compute @workgroup_size(8, 8, 1) 
fn cascade(@builtin(global_invocation_id) param_1: vec3<u32>) {
    global = param_1;
    function_1();
}

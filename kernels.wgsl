struct type_6 {
    member: vec2<f32>,
    member_1: f32,
    member_2: f32,
    member_3: vec4<f32>,
    member_4: vec4<f32>,
    member_5: vec4<f32>,
    member_6: vec4<f32>,
    member_7: vec4<f32>,
}

struct type_7 {
    member: type_6,
}

struct type_10 {
    member: array<vec4<f32>>,
}

struct type_15 {
    member: f32,
    member_1: f32,
}

struct type_17 {
    member: f32,
    member_1: f32,
    member_2: f32,
}

struct type_20 {
    member: array<u32>,
}

struct type_27 {
    member: u32,
    member_1: u32,
}

var<private> global: vec3<u32>;
@group(0) @binding(0) 
var<storage> global_1: type_7;
@group(0) @binding(1) 
var<storage> global_2: type_10;
@group(0) @binding(2) 
var<storage, read_write> global_3: type_10;
@group(0) @binding(3) 
var<storage, read_write> global_4: type_20;

fn function_() {
    var phi_404_: i32;
    var phi_422_: i32;
    var phi_467_: i32;
    var phi_485_: i32;
    var phi_531_: i32;
    var phi_549_: i32;
    var phi_595_: i32;
    var phi_613_: i32;
    var phi_690_: i32;
    var phi_708_: i32;
    var phi_753_: i32;
    var phi_771_: i32;
    var phi_817_: i32;
    var phi_835_: i32;
    var phi_881_: i32;
    var phi_899_: i32;
    var phi_980_: i32;
    var phi_998_: i32;
    var phi_1043_: i32;
    var phi_1061_: i32;
    var phi_1107_: i32;
    var phi_1125_: i32;
    var phi_1171_: i32;
    var phi_1189_: i32;
    var phi_1231_: type_17;
    var phi_1232_: type_17;
    var phi_1233_: bool;
    var phi_1234_: type_17;
    var phi_1235_: bool;
    var phi_1236_: type_17;
    var phi_1237_: bool;
    var phi_1241_: type_17;

    switch bitcast<i32>(0u) {
        default: {
            let _e116 = global;
            let _e119 = arrayLength((&global_2.member));
            let _e125 = global_1.member.member[0u];
            let _e130 = select(select(u32(_e125), 0u, (_e125 < 0f)), 4294967295u, (_e125 > 4294967000f));
            let _e134 = global_1.member.member[1u];
            let _e139 = select(select(u32(_e134), 0u, (_e134 < 0f)), 4294967295u, (_e134 > 4294967000f));
            if (_e116.x < _e130) {
                if (_e116.y < _e139) {
                    let _e146 = f32(_e130);
                    let _e150 = f32(_e139);
                    let _e154 = global_1.member.member_2;
                    let _e155 = (((f32(_e116.x) + 0.5f) / _e146) - 0.5f);
                    let _e156 = (((f32(_e116.y) + 0.5f) / _e150) - 0.5f);
                    let _e163 = (1f + (((0.06f * _e154) * ((_e155 * _e155) + (_e156 * _e156))) * 2f));
                    let _e165 = (0.5f + (_e155 * _e163));
                    let _e167 = (0.5f + (_e156 * _e163));
                    if (_e165 < 0f) {
                        phi_1236_ = type_17();
                        phi_1237_ = true;
                    } else {
                        if (_e165 > 1f) {
                            phi_1234_ = type_17();
                            phi_1235_ = true;
                        } else {
                            if (_e167 < 0f) {
                                phi_1232_ = type_17();
                                phi_1233_ = true;
                            } else {
                                let _e171 = (_e167 > 1f);
                                if _e171 {
                                    phi_1231_ = type_17();
                                } else {
                                    let _e176 = ((1.2f / f32(select(1u, _e130, (1u < _e130)))) * _e154);
                                    let _e179 = (((_e165 + _e176) * _e146) - 0.5f);
                                    let _e180 = (_e167 * _e150);
                                    let _e181 = (_e180 - 0.5f);
                                    let _e182 = floor(_e179);
                                    let _e183 = floor(_e181);
                                    let _e184 = (_e179 - _e182);
                                    let _e185 = (_e181 - _e183);
                                    let _e192 = select(0i, select(select(i32(_e182), i32(-2147483648), (_e182 < -2147483600f)), 2147483647i, (_e182 > 2147483500f)), (_e182 == _e182));
                                    let _e199 = select(0i, select(select(i32(_e183), i32(-2147483648), (_e183 < -2147483600f)), 2147483647i, (_e183 > 2147483500f)), (_e183 == _e183));
                                    let _e201 = (bitcast<i32>(_e130) - 1i);
                                    let _e202 = (0i <= _e201);
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    let _e203 = (_e192 < 0i);
                                    if _e203 {
                                        phi_404_ = 0i;
                                    } else {
                                        phi_404_ = select(_e192, _e201, (_e192 > _e201));
                                    }
                                    let _e207 = phi_404_;
                                    let _e210 = (bitcast<i32>(_e139) - 1i);
                                    let _e211 = (0i <= _e210);
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    let _e212 = (_e199 < 0i);
                                    if _e212 {
                                        phi_422_ = 0i;
                                    } else {
                                        phi_422_ = select(_e199, _e210, (_e199 > _e210));
                                    }
                                    let _e216 = phi_422_;
                                    let _e219 = ((bitcast<u32>(_e216) * _e130) + bitcast<u32>(_e207));
                                    if (_e219 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e223 = global_2.member[_e219][0u];
                                    let _e224 = (_e192 + 1i);
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    let _e225 = (_e224 < 0i);
                                    if _e225 {
                                        phi_467_ = 0i;
                                    } else {
                                        phi_467_ = select(_e224, _e201, (_e224 > _e201));
                                    }
                                    let _e229 = phi_467_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e212 {
                                        phi_485_ = 0i;
                                    } else {
                                        phi_485_ = select(_e199, _e210, (_e199 > _e210));
                                    }
                                    let _e234 = phi_485_;
                                    let _e237 = ((bitcast<u32>(_e234) * _e130) + bitcast<u32>(_e229));
                                    if (_e237 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e241 = global_2.member[_e237][0u];
                                    let _e244 = (_e223 + ((_e241 - _e223) * _e184));
                                    let _e245 = (_e199 + 1i);
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    if _e203 {
                                        phi_531_ = 0i;
                                    } else {
                                        phi_531_ = select(_e192, _e201, (_e192 > _e201));
                                    }
                                    let _e249 = phi_531_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    let _e251 = (_e245 < 0i);
                                    if _e251 {
                                        phi_549_ = 0i;
                                    } else {
                                        phi_549_ = select(_e245, _e210, (_e245 > _e210));
                                    }
                                    let _e255 = phi_549_;
                                    let _e258 = ((bitcast<u32>(_e255) * _e130) + bitcast<u32>(_e249));
                                    if (_e258 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e262 = global_2.member[_e258][0u];
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    if _e225 {
                                        phi_595_ = 0i;
                                    } else {
                                        phi_595_ = select(_e224, _e201, (_e224 > _e201));
                                    }
                                    let _e266 = phi_595_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e251 {
                                        phi_613_ = 0i;
                                    } else {
                                        phi_613_ = select(_e245, _e210, (_e245 > _e210));
                                    }
                                    let _e271 = phi_613_;
                                    let _e274 = ((bitcast<u32>(_e271) * _e130) + bitcast<u32>(_e266));
                                    if (_e274 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e278 = global_2.member[_e274][0u];
                                    let _e286 = ((_e165 * _e146) - 0.5f);
                                    let _e287 = floor(_e286);
                                    let _e288 = (_e286 - _e287);
                                    let _e295 = select(0i, select(select(i32(_e287), i32(-2147483648), (_e287 < -2147483600f)), 2147483647i, (_e287 > 2147483500f)), (_e287 == _e287));
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    let _e296 = (_e295 < 0i);
                                    if _e296 {
                                        phi_690_ = 0i;
                                    } else {
                                        phi_690_ = select(_e295, _e201, (_e295 > _e201));
                                    }
                                    let _e300 = phi_690_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e212 {
                                        phi_708_ = 0i;
                                    } else {
                                        phi_708_ = select(_e199, _e210, (_e199 > _e210));
                                    }
                                    let _e305 = phi_708_;
                                    let _e308 = ((bitcast<u32>(_e305) * _e130) + bitcast<u32>(_e300));
                                    if (_e308 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e312 = global_2.member[_e308][1u];
                                    let _e313 = (_e295 + 1i);
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    let _e314 = (_e313 < 0i);
                                    if _e314 {
                                        phi_753_ = 0i;
                                    } else {
                                        phi_753_ = select(_e313, _e201, (_e313 > _e201));
                                    }
                                    let _e318 = phi_753_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e212 {
                                        phi_771_ = 0i;
                                    } else {
                                        phi_771_ = select(_e199, _e210, (_e199 > _e210));
                                    }
                                    let _e323 = phi_771_;
                                    let _e326 = ((bitcast<u32>(_e323) * _e130) + bitcast<u32>(_e318));
                                    if (_e326 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e330 = global_2.member[_e326][1u];
                                    let _e333 = (_e312 + ((_e330 - _e312) * _e288));
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    if _e296 {
                                        phi_817_ = 0i;
                                    } else {
                                        phi_817_ = select(_e295, _e201, (_e295 > _e201));
                                    }
                                    let _e337 = phi_817_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e251 {
                                        phi_835_ = 0i;
                                    } else {
                                        phi_835_ = select(_e245, _e210, (_e245 > _e210));
                                    }
                                    let _e342 = phi_835_;
                                    let _e345 = ((bitcast<u32>(_e342) * _e130) + bitcast<u32>(_e337));
                                    if (_e345 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e349 = global_2.member[_e345][1u];
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    if _e314 {
                                        phi_881_ = 0i;
                                    } else {
                                        phi_881_ = select(_e313, _e201, (_e313 > _e201));
                                    }
                                    let _e353 = phi_881_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e251 {
                                        phi_899_ = 0i;
                                    } else {
                                        phi_899_ = select(_e245, _e210, (_e245 > _e210));
                                    }
                                    let _e358 = phi_899_;
                                    let _e361 = ((bitcast<u32>(_e358) * _e130) + bitcast<u32>(_e353));
                                    if (_e361 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e365 = global_2.member[_e361][1u];
                                    let _e374 = (((_e165 - _e176) * _e146) - 0.5f);
                                    let _e375 = floor(_e374);
                                    let _e376 = (_e374 - _e375);
                                    let _e383 = select(0i, select(select(i32(_e375), i32(-2147483648), (_e375 < -2147483600f)), 2147483647i, (_e375 > 2147483500f)), (_e375 == _e375));
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    let _e384 = (_e383 < 0i);
                                    if _e384 {
                                        phi_980_ = 0i;
                                    } else {
                                        phi_980_ = select(_e383, _e201, (_e383 > _e201));
                                    }
                                    let _e388 = phi_980_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e212 {
                                        phi_998_ = 0i;
                                    } else {
                                        phi_998_ = select(_e199, _e210, (_e199 > _e210));
                                    }
                                    let _e393 = phi_998_;
                                    let _e396 = ((bitcast<u32>(_e393) * _e130) + bitcast<u32>(_e388));
                                    if (_e396 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e400 = global_2.member[_e396][2u];
                                    let _e401 = (_e383 + 1i);
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    let _e402 = (_e401 < 0i);
                                    if _e402 {
                                        phi_1043_ = 0i;
                                    } else {
                                        phi_1043_ = select(_e401, _e201, (_e401 > _e201));
                                    }
                                    let _e406 = phi_1043_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e212 {
                                        phi_1061_ = 0i;
                                    } else {
                                        phi_1061_ = select(_e199, _e210, (_e199 > _e210));
                                    }
                                    let _e411 = phi_1061_;
                                    let _e414 = ((bitcast<u32>(_e411) * _e130) + bitcast<u32>(_e406));
                                    if (_e414 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e418 = global_2.member[_e414][2u];
                                    let _e421 = (_e400 + ((_e418 - _e400) * _e376));
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    if _e384 {
                                        phi_1107_ = 0i;
                                    } else {
                                        phi_1107_ = select(_e383, _e201, (_e383 > _e201));
                                    }
                                    let _e425 = phi_1107_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e251 {
                                        phi_1125_ = 0i;
                                    } else {
                                        phi_1125_ = select(_e245, _e210, (_e245 > _e210));
                                    }
                                    let _e430 = phi_1125_;
                                    let _e433 = ((bitcast<u32>(_e430) * _e130) + bitcast<u32>(_e425));
                                    if (_e433 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e437 = global_2.member[_e433][2u];
                                    if _e202 {
                                    } else {
                                        break;
                                    }
                                    if _e402 {
                                        phi_1171_ = 0i;
                                    } else {
                                        phi_1171_ = select(_e401, _e201, (_e401 > _e201));
                                    }
                                    let _e441 = phi_1171_;
                                    if _e211 {
                                    } else {
                                        break;
                                    }
                                    if _e251 {
                                        phi_1189_ = 0i;
                                    } else {
                                        phi_1189_ = select(_e245, _e210, (_e245 > _e210));
                                    }
                                    let _e446 = phi_1189_;
                                    let _e449 = ((bitcast<u32>(_e446) * _e130) + bitcast<u32>(_e441));
                                    if (_e449 < _e119) {
                                    } else {
                                        break;
                                    }
                                    let _e453 = global_2.member[_e449][2u];
                                    let _e466 = (1f - ((_e154 * 0.28f) * (0.5f + (0.5f * cos((_e180 * 3.1415927f))))));
                                    phi_1231_ = type_17(((_e244 + (((_e262 + ((_e278 - _e262) * _e184)) - _e244) * _e185)) * _e466), ((_e333 + (((_e349 + ((_e365 - _e349) * _e288)) - _e333) * _e185)) * _e466), ((_e421 + (((_e437 + ((_e453 - _e437) * _e376)) - _e421) * _e185)) * _e466));
                                }
                                let _e472 = phi_1231_;
                                phi_1232_ = _e472;
                                phi_1233_ = _e171;
                            }
                            let _e474 = phi_1232_;
                            let _e476 = phi_1233_;
                            phi_1234_ = _e474;
                            phi_1235_ = _e476;
                        }
                        let _e478 = phi_1234_;
                        let _e480 = phi_1235_;
                        phi_1236_ = _e478;
                        phi_1237_ = _e480;
                    }
                    let _e482 = phi_1236_;
                    let _e484 = phi_1237_;
                    if _e484 {
                        phi_1241_ = type_17(0f, 0f, 0f);
                    } else {
                        phi_1241_ = _e482;
                    }
                    let _e486 = phi_1241_;
                    let _e492 = ((_e116.y * _e130) + _e116.x);
                    if (_e492 < arrayLength((&global_3.member))) {
                    } else {
                        break;
                    }
                    global_3.member[_e492] = vec4<f32>(_e486.member, _e486.member_1, _e486.member_2, 1f);
                }
            }
            break;
        }
    }
    return;
}

fn function_1() {
    var phi_4683_: type_17;
    var phi_4693_: type_17;
    var phi_4703_: type_17;

    switch bitcast<i32>(0u) {
        default: {
            let _e116 = global;
            let _e122 = global_1.member.member[0u];
            let _e127 = select(select(u32(_e122), 0u, (_e122 < 0f)), 4294967295u, (_e122 > 4294967000f));
            let _e131 = global_1.member.member[1u];
            if (_e116.x < _e127) {
                if (_e116.y < select(select(u32(_e131), 0u, (_e131 < 0f)), 4294967295u, (_e131 > 4294967000f))) {
                    let _e147 = global_1.member.member_1;
                    let _e150 = global_1.member.member_4;
                    let _e156 = global_1.member.member_5;
                    let _e162 = global_1.member.member_6;
                    let _e168 = global_1.member.member_7;
                    let _e173 = (((f32(_e116.x) + 0.5f) / f32(_e127)) + (_e147 * 0.1f));
                    let _e176 = ((_e173 - floor(_e173)) * 4f);
                    if (_e176 < 1f) {
                        phi_4703_ = type_17(_e156.x, _e156.y, _e156.z);
                    } else {
                        if (_e176 < 2f) {
                            phi_4693_ = type_17(_e162.x, _e162.y, _e162.z);
                        } else {
                            if (_e176 < 3f) {
                                phi_4683_ = type_17(_e168.x, _e168.y, _e168.z);
                            } else {
                                phi_4683_ = type_17(_e150.x, _e150.y, _e150.z);
                            }
                            let _e183 = phi_4683_;
                            phi_4693_ = _e183;
                        }
                        let _e186 = phi_4693_;
                        phi_4703_ = _e186;
                    }
                    let _e189 = phi_4703_;
                    let _e195 = ((_e116.y * _e127) + _e116.x);
                    if (_e195 < arrayLength((&global_3.member))) {
                    } else {
                        break;
                    }
                    global_3.member[_e195] = vec4<f32>(_e189.member, _e189.member_1, _e189.member_2, 1f);
                }
            }
            break;
        }
    }
    return;
}

fn function_2() {
    switch bitcast<i32>(0u) {
        default: {
            let _e116 = global;
            let _e124 = global_1.member.member[0u];
            let _e129 = select(select(u32(_e124), 0u, (_e124 < 0f)), 4294967295u, (_e124 > 4294967000f));
            let _e133 = global_1.member.member[1u];
            if (_e116.x < _e129) {
                if (_e116.y < select(select(u32(_e133), 0u, (_e133 < 0f)), 4294967295u, (_e133 > 4294967000f))) {
                    let _e144 = ((_e116.y * _e129) + _e116.x);
                    if (_e144 < arrayLength((&global_2.member))) {
                    } else {
                        break;
                    }
                    let _e149 = global_2.member[_e144][0u];
                    let _e153 = global_2.member[_e144][1u];
                    let _e157 = global_2.member[_e144][2u];
                    let _e159 = select(_e157, 0f, (_e157 < 0f));
                    let _e163 = ((select(_e159, 1f, (_e159 > 1f)) * 255f) + 0.5f);
                    let _e170 = select(_e153, 0f, (_e153 < 0f));
                    let _e174 = ((select(_e170, 1f, (_e170 > 1f)) * 255f) + 0.5f);
                    let _e184 = select(_e149, 0f, (_e149 < 0f));
                    let _e188 = ((select(_e184, 1f, (_e184 > 1f)) * 255f) + 0.5f);
                    if (_e144 < arrayLength((&global_4.member))) {
                    } else {
                        break;
                    }
                    global_4.member[_e144] = (((select(select(u32(_e163), 0u, (_e163 < 0f)), 4294967295u, (_e163 > 4294967000f)) | (select(select(u32(_e174), 0u, (_e174 < 0f)), 4294967295u, (_e174 > 4294967000f)) << bitcast<u32>(8i))) | (select(select(u32(_e188), 0u, (_e188 < 0f)), 4294967295u, (_e188 > 4294967000f)) << bitcast<u32>(16i))) | 4278190080u);
                }
            }
            break;
        }
    }
    return;
}

fn function_3() {
    var local: array<array<u32, 4>, 4>;
    var phi_1785_: i32;
    var phi_1803_: i32;
    var phi_1848_: i32;
    var phi_1866_: i32;
    var phi_1912_: i32;
    var phi_1930_: i32;
    var phi_1976_: i32;
    var phi_1994_: i32;

    switch bitcast<i32>(0u) {
        default: {
            let _e117 = global;
            let _e120 = arrayLength((&global_2.member));
            let _e126 = global_1.member.member[0u];
            let _e131 = select(select(u32(_e126), 0u, (_e126 < 0f)), 4294967295u, (_e126 > 4294967000f));
            let _e135 = global_1.member.member[1u];
            let _e140 = select(select(u32(_e135), 0u, (_e135 < 0f)), 4294967295u, (_e135 > 4294967000f));
            if (_e117.x < _e131) {
                if (_e117.y < _e140) {
                    let _e145 = f32(_e117.x);
                    let _e146 = (_e145 + 0.5f);
                    let _e149 = f32(_e117.y);
                    let _e150 = (_e149 + 0.5f);
                    let _e155 = global_1.member.member_2;
                    let _e158 = global_1.member.member_3;
                    let _e164 = global_1.member.member_4;
                    let _e168 = floor(_e145);
                    let _e169 = floor(_e149);
                    let _e170 = (_e145 - _e168);
                    let _e171 = (_e149 - _e169);
                    let _e178 = select(0i, select(select(i32(_e168), i32(-2147483648), (_e168 < -2147483600f)), 2147483647i, (_e168 > 2147483500f)), (_e168 == _e168));
                    let _e185 = select(0i, select(select(i32(_e169), i32(-2147483648), (_e169 < -2147483600f)), 2147483647i, (_e169 > 2147483500f)), (_e169 == _e169));
                    let _e187 = (bitcast<i32>(_e131) - 1i);
                    let _e188 = (0i <= _e187);
                    if _e188 {
                    } else {
                        break;
                    }
                    let _e189 = (_e178 < 0i);
                    if _e189 {
                        phi_1785_ = 0i;
                    } else {
                        phi_1785_ = select(_e178, _e187, (_e178 > _e187));
                    }
                    let _e193 = phi_1785_;
                    let _e196 = (bitcast<i32>(_e140) - 1i);
                    let _e197 = (0i <= _e196);
                    if _e197 {
                    } else {
                        break;
                    }
                    let _e198 = (_e185 < 0i);
                    if _e198 {
                        phi_1803_ = 0i;
                    } else {
                        phi_1803_ = select(_e185, _e196, (_e185 > _e196));
                    }
                    let _e202 = phi_1803_;
                    let _e205 = ((bitcast<u32>(_e202) * _e131) + bitcast<u32>(_e193));
                    if (_e205 < _e120) {
                    } else {
                        break;
                    }
                    let _e209 = global_2.member[_e205][0u];
                    let _e212 = global_2.member[_e205][1u];
                    let _e215 = global_2.member[_e205][2u];
                    let _e216 = (_e178 + 1i);
                    if _e188 {
                    } else {
                        break;
                    }
                    let _e217 = (_e216 < 0i);
                    if _e217 {
                        phi_1848_ = 0i;
                    } else {
                        phi_1848_ = select(_e216, _e187, (_e216 > _e187));
                    }
                    let _e221 = phi_1848_;
                    if _e197 {
                    } else {
                        break;
                    }
                    if _e198 {
                        phi_1866_ = 0i;
                    } else {
                        phi_1866_ = select(_e185, _e196, (_e185 > _e196));
                    }
                    let _e226 = phi_1866_;
                    let _e229 = ((bitcast<u32>(_e226) * _e131) + bitcast<u32>(_e221));
                    if (_e229 < _e120) {
                    } else {
                        break;
                    }
                    let _e233 = global_2.member[_e229][0u];
                    let _e236 = global_2.member[_e229][1u];
                    let _e239 = global_2.member[_e229][2u];
                    let _e246 = (_e209 + ((_e233 - _e209) * _e170));
                    let _e247 = (_e212 + ((_e236 - _e212) * _e170));
                    let _e248 = (_e215 + ((_e239 - _e215) * _e170));
                    let _e249 = (_e185 + 1i);
                    if _e188 {
                    } else {
                        break;
                    }
                    if _e189 {
                        phi_1912_ = 0i;
                    } else {
                        phi_1912_ = select(_e178, _e187, (_e178 > _e187));
                    }
                    let _e253 = phi_1912_;
                    if _e197 {
                    } else {
                        break;
                    }
                    let _e255 = (_e249 < 0i);
                    if _e255 {
                        phi_1930_ = 0i;
                    } else {
                        phi_1930_ = select(_e249, _e196, (_e249 > _e196));
                    }
                    let _e259 = phi_1930_;
                    let _e262 = ((bitcast<u32>(_e259) * _e131) + bitcast<u32>(_e253));
                    if (_e262 < _e120) {
                    } else {
                        break;
                    }
                    let _e266 = global_2.member[_e262][0u];
                    let _e269 = global_2.member[_e262][1u];
                    let _e272 = global_2.member[_e262][2u];
                    if _e188 {
                    } else {
                        break;
                    }
                    if _e217 {
                        phi_1976_ = 0i;
                    } else {
                        phi_1976_ = select(_e216, _e187, (_e216 > _e187));
                    }
                    let _e276 = phi_1976_;
                    if _e197 {
                    } else {
                        break;
                    }
                    if _e255 {
                        phi_1994_ = 0i;
                    } else {
                        phi_1994_ = select(_e249, _e196, (_e249 > _e196));
                    }
                    let _e281 = phi_1994_;
                    let _e284 = ((bitcast<u32>(_e281) * _e131) + bitcast<u32>(_e276));
                    if (_e284 < _e120) {
                    } else {
                        break;
                    }
                    let _e288 = global_2.member[_e284][0u];
                    let _e291 = global_2.member[_e284][1u];
                    let _e294 = global_2.member[_e284][2u];
                    let _e310 = (_e246 + (((_e266 + ((_e288 - _e266) * _e170)) - _e246) * _e171));
                    let _e311 = (_e247 + (((_e269 + ((_e291 - _e269) * _e170)) - _e247) * _e171));
                    let _e312 = (_e248 + (((_e272 + ((_e294 - _e272) * _e170)) - _e248) * _e171));
                    local = array<array<u32, 4>, 4>(array<u32, 4>(0u, 8u, 2u, 10u), array<u32, 4>(12u, 4u, 14u, 6u), array<u32, 4>(3u, 11u, 1u, 9u), array<u32, 4>(15u, 7u, 13u, 5u));
                    let _e333 = bitcast<u32>((select(0i, select(select(i32(_e150), i32(-2147483648), (_e150 < -2147483600f)), 2147483647i, (_e150 > 2147483500f)), (_e150 == _e150)) & 3i));
                    if (_e333 < 4u) {
                    } else {
                        break;
                    }
                    let _e336 = bitcast<u32>((select(0i, select(select(i32(_e146), i32(-2147483648), (_e146 < -2147483600f)), 2147483647i, (_e146 > 2147483500f)), (_e146 == _e146)) & 3i));
                    if (_e336 < 4u) {
                    } else {
                        break;
                    }
                    let _e340 = local[_e333][_e336];
                    let _e345 = select(0f, 1f, ((((0.2126f * _e310) + (0.7152f * _e311)) + (0.0722f * _e312)) > ((f32(_e340) + 0.5f) * 0.0625f)));
                    let _e366 = ((_e117.y * _e131) + _e117.x);
                    if (_e366 < arrayLength((&global_3.member))) {
                    } else {
                        break;
                    }
                    global_3.member[_e366] = vec4<f32>((_e310 + (((_e158.x + ((_e164.x - _e158.x) * _e345)) - _e310) * _e155)), (_e311 + (((_e158.y + ((_e164.y - _e158.y) * _e345)) - _e311) * _e155)), (_e312 + (((_e158.z + ((_e164.z - _e158.z) * _e345)) - _e312) * _e155)), 1f);
                }
            }
            break;
        }
    }
    return;
}

fn function_4() {
    var phi_2238_: type_27;
    var phi_2241_: f32;
    var phi_2243_: f32;
    var phi_2245_: f32;
    var phi_2247_: type_15;
    var phi_2239_: type_27;
    var phi_2270_: type_27;
    var phi_2242_: f32;
    var phi_2244_: f32;
    var phi_2246_: f32;
    var phi_2248_: type_15;
    var local_1: f32;
    var local_2: f32;
    var phi_2319_: type_27;
    var phi_2322_: f32;
    var phi_2324_: f32;
    var phi_2326_: f32;
    var phi_2328_: type_15;
    var phi_2320_: type_27;
    var phi_2351_: type_27;
    var phi_2323_: f32;
    var phi_2325_: f32;
    var phi_2327_: f32;
    var phi_2329_: type_15;
    var local_3: f32;
    var local_4: f32;

    switch bitcast<i32>(0u) {
        default: {
            let _e116 = global;
            let _e122 = global_1.member.member[0u];
            let _e127 = select(select(u32(_e122), 0u, (_e122 < 0f)), 4294967295u, (_e122 > 4294967000f));
            let _e131 = global_1.member.member[1u];
            let _e136 = select(select(u32(_e131), 0u, (_e131 < 0f)), 4294967295u, (_e131 > 4294967000f));
            if (_e116.x < _e127) {
                if (_e116.y < _e136) {
                    let _e143 = f32(_e127);
                    let _e148 = ((f32(_e116.y) + 0.5f) / f32(_e136));
                    let _e151 = global_1.member.member_1;
                    let _e154 = global_1.member.member_3;
                    let _e160 = global_1.member.member_5;
                    let _e166 = global_1.member.member_6;
                    let _e172 = global_1.member.member_7;
                    let _e180 = (((f32(_e116.x) + 0.5f) / _e143) * (_e143 / f32(select(1u, _e136, (1u < _e136)))));
                    let _e183 = (_e151 * 0.25f);
                    phi_2238_ = type_27(0u, 4u);
                    phi_2241_ = 0f;
                    phi_2243_ = 0f;
                    phi_2245_ = 0.5f;
                    phi_2247_ = type_15(((_e180 * 3f) + _e183), ((_e148 * 3f) + (_e151 * -0.175f)));
                    loop {
                        let _e189 = phi_2238_;
                        let _e191 = phi_2241_;
                        let _e193 = phi_2243_;
                        let _e195 = phi_2245_;
                        let _e197 = phi_2247_;
                        local_1 = _e193;
                        local_2 = _e191;
                        if (_e189.member < _e189.member_1) {
                            phi_2239_ = type_27((_e189.member + 1u), _e189.member_1);
                            phi_2270_ = type_27(1u, _e189.member);
                        } else {
                            phi_2239_ = _e189;
                            phi_2270_ = type_27(0u, type_27().member_1);
                        }
                        let _e210 = phi_2239_;
                        let _e212 = phi_2270_;
                        let _e215 = (bitcast<i32>(_e212.member) != 0i);
                        if _e215 {
                            let _e218 = floor(_e197.member);
                            let _e219 = floor(_e197.member_1);
                            let _e220 = (_e197.member - _e218);
                            let _e221 = (_e197.member_1 - _e219);
                            let _e225 = ((_e220 * _e220) * (3f - (2f * _e220)));
                            let _e236 = select(0i, select(select(i32(_e218), i32(-2147483648), (_e218 < -2147483600f)), 2147483647i, (_e218 > 2147483500f)), (_e218 == _e218));
                            let _e243 = select(0i, select(select(i32(_e219), i32(-2147483648), (_e219 < -2147483600f)), 2147483647i, (_e219 > 2147483500f)), (_e219 == _e219));
                            let _e245 = (bitcast<u32>(_e236) * 2246822507u);
                            let _e247 = (bitcast<u32>(_e243) * 3266489909u);
                            let _e249 = ((_e245 ^ _e247) ^ 668265263u);
                            let _e253 = ((_e249 ^ (_e249 >> bitcast<u32>(16i))) * 2146121005u);
                            let _e257 = ((_e253 ^ (_e253 >> bitcast<u32>(15i))) * 2221713035u);
                            let _e264 = (f32(((_e257 ^ (_e257 >> bitcast<u32>(16i))) >> bitcast<u32>(8i))) * 0.000000059604645f);
                            let _e267 = (bitcast<u32>((_e236 + 1i)) * 2246822507u);
                            let _e269 = ((_e267 ^ _e247) ^ 668265263u);
                            let _e273 = ((_e269 ^ (_e269 >> bitcast<u32>(16i))) * 2146121005u);
                            let _e277 = ((_e273 ^ (_e273 >> bitcast<u32>(15i))) * 2221713035u);
                            let _e287 = (bitcast<u32>((_e243 + 1i)) * 3266489909u);
                            let _e289 = ((_e245 ^ _e287) ^ 668265263u);
                            let _e293 = ((_e289 ^ (_e289 >> bitcast<u32>(16i))) * 2146121005u);
                            let _e297 = ((_e293 ^ (_e293 >> bitcast<u32>(15i))) * 2221713035u);
                            let _e304 = (f32(((_e297 ^ (_e297 >> bitcast<u32>(16i))) >> bitcast<u32>(8i))) * 0.000000059604645f);
                            let _e306 = ((_e267 ^ _e287) ^ 668265263u);
                            let _e310 = ((_e306 ^ (_e306 >> bitcast<u32>(16i))) * 2146121005u);
                            let _e314 = ((_e310 ^ (_e310 >> bitcast<u32>(15i))) * 2221713035u);
                            let _e324 = (_e264 + (((f32(((_e277 ^ (_e277 >> bitcast<u32>(16i))) >> bitcast<u32>(8i))) * 0.000000059604645f) - _e264) * _e225));
                            phi_2242_ = (_e191 + _e195);
                            phi_2244_ = (_e193 + (_e195 * (_e324 + (((_e304 + (((f32(((_e314 ^ (_e314 >> bitcast<u32>(16i))) >> bitcast<u32>(8i))) * 0.000000059604645f) - _e304) * _e225)) - _e324) * ((_e221 * _e221) * (3f - (2f * _e221)))))));
                            phi_2246_ = (_e195 * 0.5f);
                            phi_2248_ = type_15(((_e197.member * 2.03f) + 17.1f), ((_e197.member_1 * 2.03f) + 9.2f));
                        } else {
                            phi_2242_ = f32();
                            phi_2244_ = f32();
                            phi_2246_ = f32();
                            phi_2248_ = type_15();
                        }
                        let _e341 = phi_2242_;
                        let _e343 = phi_2244_;
                        let _e345 = phi_2246_;
                        let _e347 = phi_2248_;
                        continue;
                        continuing {
                            phi_2238_ = _e210;
                            phi_2241_ = _e341;
                            phi_2243_ = _e343;
                            phi_2245_ = _e345;
                            phi_2247_ = _e347;
                            break if !(_e215);
                        }
                    }
                    let _e350 = local_1;
                    let _e352 = local_2;
                    let _e353 = (_e350 / _e352);
                    let _e359 = (_e353 * 2f);
                    phi_2319_ = type_27(0u, 3u);
                    phi_2322_ = 0f;
                    phi_2324_ = 0f;
                    phi_2326_ = 0.5f;
                    phi_2328_ = type_15((((_e180 * 5.1000004f) + (_e151 * -0.125f)) + _e359), (((_e148 * 5.1000004f) + _e183) + _e359));
                    loop {
                        let _e364 = phi_2319_;
                        let _e366 = phi_2322_;
                        let _e368 = phi_2324_;
                        let _e370 = phi_2326_;
                        let _e372 = phi_2328_;
                        local_3 = _e368;
                        local_4 = _e366;
                        if (_e364.member < _e364.member_1) {
                            phi_2320_ = type_27((_e364.member + 1u), _e364.member_1);
                            phi_2351_ = type_27(1u, _e364.member);
                        } else {
                            phi_2320_ = _e364;
                            phi_2351_ = type_27(0u, type_27().member_1);
                        }
                        let _e385 = phi_2320_;
                        let _e387 = phi_2351_;
                        let _e390 = (bitcast<i32>(_e387.member) != 0i);
                        if _e390 {
                            let _e393 = floor(_e372.member);
                            let _e394 = floor(_e372.member_1);
                            let _e395 = (_e372.member - _e393);
                            let _e396 = (_e372.member_1 - _e394);
                            let _e400 = ((_e395 * _e395) * (3f - (2f * _e395)));
                            let _e411 = select(0i, select(select(i32(_e393), i32(-2147483648), (_e393 < -2147483600f)), 2147483647i, (_e393 > 2147483500f)), (_e393 == _e393));
                            let _e418 = select(0i, select(select(i32(_e394), i32(-2147483648), (_e394 < -2147483600f)), 2147483647i, (_e394 > 2147483500f)), (_e394 == _e394));
                            let _e420 = (bitcast<u32>(_e411) * 2246822507u);
                            let _e422 = (bitcast<u32>(_e418) * 3266489909u);
                            let _e424 = ((_e420 ^ _e422) ^ 668265263u);
                            let _e428 = ((_e424 ^ (_e424 >> bitcast<u32>(16i))) * 2146121005u);
                            let _e432 = ((_e428 ^ (_e428 >> bitcast<u32>(15i))) * 2221713035u);
                            let _e439 = (f32(((_e432 ^ (_e432 >> bitcast<u32>(16i))) >> bitcast<u32>(8i))) * 0.000000059604645f);
                            let _e442 = (bitcast<u32>((_e411 + 1i)) * 2246822507u);
                            let _e444 = ((_e442 ^ _e422) ^ 668265263u);
                            let _e448 = ((_e444 ^ (_e444 >> bitcast<u32>(16i))) * 2146121005u);
                            let _e452 = ((_e448 ^ (_e448 >> bitcast<u32>(15i))) * 2221713035u);
                            let _e462 = (bitcast<u32>((_e418 + 1i)) * 3266489909u);
                            let _e464 = ((_e420 ^ _e462) ^ 668265263u);
                            let _e468 = ((_e464 ^ (_e464 >> bitcast<u32>(16i))) * 2146121005u);
                            let _e472 = ((_e468 ^ (_e468 >> bitcast<u32>(15i))) * 2221713035u);
                            let _e479 = (f32(((_e472 ^ (_e472 >> bitcast<u32>(16i))) >> bitcast<u32>(8i))) * 0.000000059604645f);
                            let _e481 = ((_e442 ^ _e462) ^ 668265263u);
                            let _e485 = ((_e481 ^ (_e481 >> bitcast<u32>(16i))) * 2146121005u);
                            let _e489 = ((_e485 ^ (_e485 >> bitcast<u32>(15i))) * 2221713035u);
                            let _e499 = (_e439 + (((f32(((_e452 ^ (_e452 >> bitcast<u32>(16i))) >> bitcast<u32>(8i))) * 0.000000059604645f) - _e439) * _e400));
                            phi_2323_ = (_e366 + _e370);
                            phi_2325_ = (_e368 + (_e370 * (_e499 + (((_e479 + (((f32(((_e489 ^ (_e489 >> bitcast<u32>(16i))) >> bitcast<u32>(8i))) * 0.000000059604645f) - _e479) * _e400)) - _e499) * ((_e396 * _e396) * (3f - (2f * _e396)))))));
                            phi_2327_ = (_e370 * 0.5f);
                            phi_2329_ = type_15(((_e372.member * 2.03f) + 17.1f), ((_e372.member_1 * 2.03f) + 9.2f));
                        } else {
                            phi_2323_ = f32();
                            phi_2325_ = f32();
                            phi_2327_ = f32();
                            phi_2329_ = type_15();
                        }
                        let _e516 = phi_2323_;
                        let _e518 = phi_2325_;
                        let _e520 = phi_2327_;
                        let _e522 = phi_2329_;
                        continue;
                        continuing {
                            phi_2319_ = _e385;
                            phi_2322_ = _e516;
                            phi_2324_ = _e518;
                            phi_2326_ = _e520;
                            phi_2328_ = _e522;
                            break if !(_e390);
                        }
                    }
                    let _e525 = local_3;
                    let _e527 = local_4;
                    let _e528 = (_e525 / _e527);
                    let _e530 = ((_e353 - 0.25f) * 2f);
                    let _e532 = select(_e530, 0f, (_e530 < 0f));
                    let _e534 = select(_e532, 1f, (_e532 > 1f));
                    let _e538 = ((_e534 * _e534) * (3f - (2f * _e534)));
                    let _e545 = (_e154.x + ((_e160.x - _e154.x) * _e538));
                    let _e546 = (_e154.y + ((_e160.y - _e154.y) * _e538));
                    let _e547 = (_e154.z + ((_e160.z - _e154.z) * _e538));
                    let _e549 = ((_e528 - 0.4f) * 2.5f);
                    let _e551 = select(_e549, 0f, (_e549 < 0f));
                    let _e553 = select(_e551, 1f, (_e551 > 1f));
                    let _e558 = (((_e553 * _e553) * (3f - (2f * _e553))) * 0.7f);
                    let _e565 = (_e545 + ((_e166.x - _e545) * _e558));
                    let _e566 = (_e546 + ((_e166.y - _e546) * _e558));
                    let _e567 = (_e547 + ((_e166.z - _e547) * _e558));
                    let _e571 = ((((_e353 * _e528) * 1.6f) - 0.7f) * 4f);
                    let _e573 = select(_e571, 0f, (_e571 < 0f));
                    let _e575 = select(_e573, 1f, (_e573 > 1f));
                    let _e580 = (((_e575 * _e575) * (3f - (2f * _e575))) * 0.6f);
                    let _e592 = ((_e116.y * _e127) + _e116.x);
                    if (_e592 < arrayLength((&global_3.member))) {
                    } else {
                        break;
                    }
                    global_3.member[_e592] = vec4<f32>((_e565 + ((_e172.x - _e565) * _e580)), (_e566 + ((_e172.y - _e566) * _e580)), (_e567 + ((_e172.z - _e567) * _e580)), 1f);
                }
            }
            break;
        }
    }
    return;
}

fn function_5() {
    switch bitcast<i32>(0u) {
        default: {
            let _e116 = global;
            let _e122 = global_1.member.member[0u];
            let _e127 = select(select(u32(_e122), 0u, (_e122 < 0f)), 4294967295u, (_e122 > 4294967000f));
            let _e131 = global_1.member.member[1u];
            let _e136 = select(select(u32(_e131), 0u, (_e131 < 0f)), 4294967295u, (_e131 > 4294967000f));
            if (_e116.x < _e127) {
                if (_e116.y < _e136) {
                    let _e142 = (f32(_e116.x) + 0.5f);
                    let _e146 = (f32(_e116.y) + 0.5f);
                    let _e151 = global_1.member.member_1;
                    let _e154 = global_1.member.member_3;
                    let _e160 = global_1.member.member_4;
                    let _e164 = (_e151 * 30f);
                    let _e193 = (((bitcast<u32>(select(0i, select(select(i32(_e142), i32(-2147483648), (_e142 < -2147483600f)), 2147483647i, (_e142 > 2147483500f)), (_e142 == _e142))) * 2246822507u) ^ (bitcast<u32>(select(0i, select(select(i32(_e146), i32(-2147483648), (_e146 < -2147483600f)), 2147483647i, (_e146 > 2147483500f)), (_e146 == _e146))) * 3266489909u)) ^ (bitcast<u32>(select(0i, select(select(i32(_e164), i32(-2147483648), (_e164 < -2147483600f)), 2147483647i, (_e164 > 2147483500f)), (_e164 == _e164))) * 668265263u));
                    let _e197 = ((_e193 ^ (_e193 >> bitcast<u32>(16i))) * 2146121005u);
                    let _e201 = ((_e197 ^ (_e197 >> bitcast<u32>(15i))) * 2221713035u);
                    let _e208 = (f32(((_e201 ^ (_e201 >> bitcast<u32>(16i))) >> bitcast<u32>(8i))) * 0.000000059604645f);
                    let _e220 = ((_e116.y * _e127) + _e116.x);
                    if (_e220 < arrayLength((&global_3.member))) {
                    } else {
                        break;
                    }
                    global_3.member[_e220] = vec4<f32>((_e154.x + ((_e160.x - _e154.x) * _e208)), (_e154.y + ((_e160.y - _e154.y) * _e208)), (_e154.z + ((_e160.z - _e154.z) * _e208)), 1f);
                }
            }
            break;
        }
    }
    return;
}

fn function_6() {
    var phi_2940_: i32;
    var phi_2958_: i32;
    var phi_3003_: i32;
    var phi_3021_: i32;
    var phi_3067_: i32;
    var phi_3085_: i32;
    var phi_3131_: i32;
    var phi_3149_: i32;

    switch bitcast<i32>(0u) {
        default: {
            let _e116 = global;
            let _e119 = arrayLength((&global_2.member));
            let _e125 = global_1.member.member[0u];
            let _e130 = select(select(u32(_e125), 0u, (_e125 < 0f)), 4294967295u, (_e125 > 4294967000f));
            let _e134 = global_1.member.member[1u];
            let _e139 = select(select(u32(_e134), 0u, (_e134 < 0f)), 4294967295u, (_e134 > 4294967000f));
            if (_e116.x < _e130) {
                if (_e116.y < _e139) {
                    let _e144 = f32(_e116.x);
                    let _e148 = f32(_e116.y);
                    let _e154 = global_1.member.member_2;
                    let _e155 = floor(_e144);
                    let _e156 = floor(_e148);
                    let _e157 = (_e144 - _e155);
                    let _e158 = (_e148 - _e156);
                    let _e165 = select(0i, select(select(i32(_e155), i32(-2147483648), (_e155 < -2147483600f)), 2147483647i, (_e155 > 2147483500f)), (_e155 == _e155));
                    let _e172 = select(0i, select(select(i32(_e156), i32(-2147483648), (_e156 < -2147483600f)), 2147483647i, (_e156 > 2147483500f)), (_e156 == _e156));
                    let _e174 = (bitcast<i32>(_e130) - 1i);
                    let _e175 = (0i <= _e174);
                    if _e175 {
                    } else {
                        break;
                    }
                    let _e176 = (_e165 < 0i);
                    if _e176 {
                        phi_2940_ = 0i;
                    } else {
                        phi_2940_ = select(_e165, _e174, (_e165 > _e174));
                    }
                    let _e180 = phi_2940_;
                    let _e183 = (bitcast<i32>(_e139) - 1i);
                    let _e184 = (0i <= _e183);
                    if _e184 {
                    } else {
                        break;
                    }
                    let _e185 = (_e172 < 0i);
                    if _e185 {
                        phi_2958_ = 0i;
                    } else {
                        phi_2958_ = select(_e172, _e183, (_e172 > _e183));
                    }
                    let _e189 = phi_2958_;
                    let _e192 = ((bitcast<u32>(_e189) * _e130) + bitcast<u32>(_e180));
                    if (_e192 < _e119) {
                    } else {
                        break;
                    }
                    let _e196 = global_2.member[_e192][0u];
                    let _e199 = global_2.member[_e192][1u];
                    let _e202 = global_2.member[_e192][2u];
                    let _e203 = (_e165 + 1i);
                    if _e175 {
                    } else {
                        break;
                    }
                    let _e204 = (_e203 < 0i);
                    if _e204 {
                        phi_3003_ = 0i;
                    } else {
                        phi_3003_ = select(_e203, _e174, (_e203 > _e174));
                    }
                    let _e208 = phi_3003_;
                    if _e184 {
                    } else {
                        break;
                    }
                    if _e185 {
                        phi_3021_ = 0i;
                    } else {
                        phi_3021_ = select(_e172, _e183, (_e172 > _e183));
                    }
                    let _e213 = phi_3021_;
                    let _e216 = ((bitcast<u32>(_e213) * _e130) + bitcast<u32>(_e208));
                    if (_e216 < _e119) {
                    } else {
                        break;
                    }
                    let _e220 = global_2.member[_e216][0u];
                    let _e223 = global_2.member[_e216][1u];
                    let _e226 = global_2.member[_e216][2u];
                    let _e233 = (_e196 + ((_e220 - _e196) * _e157));
                    let _e234 = (_e199 + ((_e223 - _e199) * _e157));
                    let _e235 = (_e202 + ((_e226 - _e202) * _e157));
                    let _e236 = (_e172 + 1i);
                    if _e175 {
                    } else {
                        break;
                    }
                    if _e176 {
                        phi_3067_ = 0i;
                    } else {
                        phi_3067_ = select(_e165, _e174, (_e165 > _e174));
                    }
                    let _e240 = phi_3067_;
                    if _e184 {
                    } else {
                        break;
                    }
                    let _e242 = (_e236 < 0i);
                    if _e242 {
                        phi_3085_ = 0i;
                    } else {
                        phi_3085_ = select(_e236, _e183, (_e236 > _e183));
                    }
                    let _e246 = phi_3085_;
                    let _e249 = ((bitcast<u32>(_e246) * _e130) + bitcast<u32>(_e240));
                    if (_e249 < _e119) {
                    } else {
                        break;
                    }
                    let _e253 = global_2.member[_e249][0u];
                    let _e256 = global_2.member[_e249][1u];
                    let _e259 = global_2.member[_e249][2u];
                    if _e175 {
                    } else {
                        break;
                    }
                    if _e204 {
                        phi_3131_ = 0i;
                    } else {
                        phi_3131_ = select(_e203, _e174, (_e203 > _e174));
                    }
                    let _e263 = phi_3131_;
                    if _e184 {
                    } else {
                        break;
                    }
                    if _e242 {
                        phi_3149_ = 0i;
                    } else {
                        phi_3149_ = select(_e236, _e183, (_e236 > _e183));
                    }
                    let _e268 = phi_3149_;
                    let _e271 = ((bitcast<u32>(_e268) * _e130) + bitcast<u32>(_e263));
                    if (_e271 < _e119) {
                    } else {
                        break;
                    }
                    let _e275 = global_2.member[_e271][0u];
                    let _e278 = global_2.member[_e271][1u];
                    let _e281 = global_2.member[_e271][2u];
                    let _e297 = (_e233 + (((_e253 + ((_e275 - _e253) * _e157)) - _e233) * _e158));
                    let _e298 = (_e234 + (((_e256 + ((_e278 - _e256) * _e157)) - _e234) * _e158));
                    let _e299 = (_e235 + (((_e259 + ((_e281 - _e259) * _e157)) - _e235) * _e158));
                    let _e314 = ((_e116.y * _e130) + _e116.x);
                    if (_e314 < arrayLength((&global_3.member))) {
                    } else {
                        break;
                    }
                    global_3.member[_e314] = vec4<f32>((_e297 + (((1f - _e297) - _e297) * _e154)), (_e298 + (((1f - _e298) - _e298) * _e154)), (_e299 + (((1f - _e299) - _e299) * _e154)), 1f);
                }
            }
            break;
        }
    }
    return;
}

fn function_7() {
    var phi_3316_: i32;
    var phi_3334_: i32;
    var phi_3379_: i32;
    var phi_3397_: i32;
    var phi_3443_: i32;
    var phi_3461_: i32;
    var phi_3507_: i32;
    var phi_3525_: i32;

    switch bitcast<i32>(0u) {
        default: {
            let _e116 = global;
            let _e119 = arrayLength((&global_2.member));
            let _e125 = global_1.member.member[0u];
            let _e130 = select(select(u32(_e125), 0u, (_e125 < 0f)), 4294967295u, (_e125 > 4294967000f));
            let _e134 = global_1.member.member[1u];
            let _e139 = select(select(u32(_e134), 0u, (_e134 < 0f)), 4294967295u, (_e134 > 4294967000f));
            if (_e116.x < _e130) {
                if (_e116.y < _e139) {
                    let _e144 = f32(_e116.x);
                    let _e148 = f32(_e116.y);
                    let _e154 = global_1.member.member_2;
                    let _e155 = floor(_e144);
                    let _e156 = floor(_e148);
                    let _e157 = (_e144 - _e155);
                    let _e158 = (_e148 - _e156);
                    let _e165 = select(0i, select(select(i32(_e155), i32(-2147483648), (_e155 < -2147483600f)), 2147483647i, (_e155 > 2147483500f)), (_e155 == _e155));
                    let _e172 = select(0i, select(select(i32(_e156), i32(-2147483648), (_e156 < -2147483600f)), 2147483647i, (_e156 > 2147483500f)), (_e156 == _e156));
                    let _e174 = (bitcast<i32>(_e130) - 1i);
                    let _e175 = (0i <= _e174);
                    if _e175 {
                    } else {
                        break;
                    }
                    let _e176 = (_e165 < 0i);
                    if _e176 {
                        phi_3316_ = 0i;
                    } else {
                        phi_3316_ = select(_e165, _e174, (_e165 > _e174));
                    }
                    let _e180 = phi_3316_;
                    let _e183 = (bitcast<i32>(_e139) - 1i);
                    let _e184 = (0i <= _e183);
                    if _e184 {
                    } else {
                        break;
                    }
                    let _e185 = (_e172 < 0i);
                    if _e185 {
                        phi_3334_ = 0i;
                    } else {
                        phi_3334_ = select(_e172, _e183, (_e172 > _e183));
                    }
                    let _e189 = phi_3334_;
                    let _e192 = ((bitcast<u32>(_e189) * _e130) + bitcast<u32>(_e180));
                    if (_e192 < _e119) {
                    } else {
                        break;
                    }
                    let _e196 = global_2.member[_e192][0u];
                    let _e199 = global_2.member[_e192][1u];
                    let _e202 = global_2.member[_e192][2u];
                    let _e203 = (_e165 + 1i);
                    if _e175 {
                    } else {
                        break;
                    }
                    let _e204 = (_e203 < 0i);
                    if _e204 {
                        phi_3379_ = 0i;
                    } else {
                        phi_3379_ = select(_e203, _e174, (_e203 > _e174));
                    }
                    let _e208 = phi_3379_;
                    if _e184 {
                    } else {
                        break;
                    }
                    if _e185 {
                        phi_3397_ = 0i;
                    } else {
                        phi_3397_ = select(_e172, _e183, (_e172 > _e183));
                    }
                    let _e213 = phi_3397_;
                    let _e216 = ((bitcast<u32>(_e213) * _e130) + bitcast<u32>(_e208));
                    if (_e216 < _e119) {
                    } else {
                        break;
                    }
                    let _e220 = global_2.member[_e216][0u];
                    let _e223 = global_2.member[_e216][1u];
                    let _e226 = global_2.member[_e216][2u];
                    let _e233 = (_e196 + ((_e220 - _e196) * _e157));
                    let _e234 = (_e199 + ((_e223 - _e199) * _e157));
                    let _e235 = (_e202 + ((_e226 - _e202) * _e157));
                    let _e236 = (_e172 + 1i);
                    if _e175 {
                    } else {
                        break;
                    }
                    if _e176 {
                        phi_3443_ = 0i;
                    } else {
                        phi_3443_ = select(_e165, _e174, (_e165 > _e174));
                    }
                    let _e240 = phi_3443_;
                    if _e184 {
                    } else {
                        break;
                    }
                    let _e242 = (_e236 < 0i);
                    if _e242 {
                        phi_3461_ = 0i;
                    } else {
                        phi_3461_ = select(_e236, _e183, (_e236 > _e183));
                    }
                    let _e246 = phi_3461_;
                    let _e249 = ((bitcast<u32>(_e246) * _e130) + bitcast<u32>(_e240));
                    if (_e249 < _e119) {
                    } else {
                        break;
                    }
                    let _e253 = global_2.member[_e249][0u];
                    let _e256 = global_2.member[_e249][1u];
                    let _e259 = global_2.member[_e249][2u];
                    if _e175 {
                    } else {
                        break;
                    }
                    if _e204 {
                        phi_3507_ = 0i;
                    } else {
                        phi_3507_ = select(_e203, _e174, (_e203 > _e174));
                    }
                    let _e263 = phi_3507_;
                    if _e184 {
                    } else {
                        break;
                    }
                    if _e242 {
                        phi_3525_ = 0i;
                    } else {
                        phi_3525_ = select(_e236, _e183, (_e236 > _e183));
                    }
                    let _e268 = phi_3525_;
                    let _e271 = ((bitcast<u32>(_e268) * _e130) + bitcast<u32>(_e263));
                    if (_e271 < _e119) {
                    } else {
                        break;
                    }
                    let _e275 = global_2.member[_e271][0u];
                    let _e278 = global_2.member[_e271][1u];
                    let _e281 = global_2.member[_e271][2u];
                    let _e300 = (((_e144 + 0.5f) / f32(_e130)) - 0.5f);
                    let _e301 = (((_e148 + 0.5f) / f32(_e139)) - 0.5f);
                    let _e308 = (((sqrt(((_e300 * _e300) + (_e301 * _e301))) * 1.4142135f) - 0.35f) * 1.5384616f);
                    let _e310 = select(_e308, 0f, (_e308 < 0f));
                    let _e312 = select(_e310, 1f, (_e310 > 1f));
                    let _e319 = (1f - ((_e154 * ((_e312 * _e312) * (3f - (2f * _e312)))) * 0.85f));
                    let _e325 = ((_e116.y * _e130) + _e116.x);
                    if (_e325 < arrayLength((&global_3.member))) {
                    } else {
                        break;
                    }
                    global_3.member[_e325] = vec4<f32>(((_e233 + (((_e253 + ((_e275 - _e253) * _e157)) - _e233) * _e158)) * _e319), ((_e234 + (((_e256 + ((_e278 - _e256) * _e157)) - _e234) * _e158)) * _e319), ((_e235 + (((_e259 + ((_e281 - _e259) * _e157)) - _e235) * _e158)) * _e319), 1f);
                }
            }
            break;
        }
    }
    return;
}

fn function_8() {
    var phi_6187_: bool;
    var phi_3804_: type_17;
    var phi_3805_: type_17;
    var phi_4059_: type_17;

    switch bitcast<i32>(0u) {
        default: {
            let _e116 = global;
            let _e122 = global_1.member.member[0u];
            let _e127 = select(select(u32(_e122), 0u, (_e122 < 0f)), 4294967295u, (_e122 > 4294967000f));
            let _e131 = global_1.member.member[1u];
            let _e136 = select(select(u32(_e131), 0u, (_e131 < 0f)), 4294967295u, (_e131 > 4294967000f));
            if (_e116.x < _e127) {
                if (_e116.y < _e136) {
                    let _e143 = f32(_e127);
                    let _e144 = ((f32(_e116.x) + 0.5f) / _e143);
                    let _e148 = ((f32(_e116.y) + 0.5f) / f32(_e136));
                    let _e151 = global_1.member.member_1;
                    let _e154 = global_1.member.member_3;
                    let _e160 = global_1.member.member_4;
                    let _e166 = global_1.member.member_5;
                    let _e172 = global_1.member.member_6;
                    let _e178 = global_1.member.member_7;
                    if (_e148 < 0.56f) {
                        let _e284 = (_e148 * 1.7857143f);
                        let _e288 = (_e284 * _e284);
                        let _e295 = (_e154.x + (((_e178.x * 0.35f) - _e154.x) * _e288));
                        let _e296 = (_e154.y + (((_e178.y * 0.35f) - _e154.y) * _e288));
                        let _e297 = (_e154.z + (((_e178.z * 0.35f) - _e154.z) * _e288));
                        let _e298 = type_17(_e295, _e296, _e297);
                        let _e303 = (_e143 / f32(select(1u, _e136, (1u < _e136))));
                        let _e306 = floor(((_e144 * 160f) * _e303));
                        let _e307 = floor((_e148 * 90f));
                        let _e327 = (((bitcast<u32>(select(0i, select(select(i32(_e306), i32(-2147483648), (_e306 < -2147483600f)), 2147483647i, (_e306 > 2147483500f)), (_e306 == _e306))) * 2246822507u) ^ (bitcast<u32>(select(0i, select(select(i32(_e307), i32(-2147483648), (_e307 < -2147483600f)), 2147483647i, (_e307 > 2147483500f)), (_e307 == _e307))) * 3266489909u)) ^ 668265263u);
                        let _e331 = ((_e327 ^ (_e327 >> bitcast<u32>(16i))) * 2146121005u);
                        let _e335 = ((_e331 ^ (_e331 >> bitcast<u32>(15i))) * 2221713035u);
                        let _e341 = f32(((_e335 ^ (_e335 >> bitcast<u32>(16i))) >> bitcast<u32>(8i)));
                        if ((_e341 * 0.000000059604645f) > 0.992f) {
                            if (_e284 < 0.7f) {
                                let _e350 = ((sin(((_e151 * 2f) + (_e341 * 0.0000023841858f))) * 0.3f) + 0.5f);
                                let _e354 = (1f - _e284);
                                phi_3804_ = type_17((_e295 + ((_e160.x * _e350) * _e354)), (_e296 + ((_e160.y * _e350) * _e354)), (_e297 + ((_e160.z * _e350) * _e354)));
                            } else {
                                phi_3804_ = _e298;
                            }
                            let _e363 = phi_3804_;
                            phi_3805_ = _e363;
                        } else {
                            phi_3805_ = _e298;
                        }
                        let _e365 = phi_3805_;
                        let _e367 = ((_e144 - 0.5f) * _e303);
                        let _e368 = (_e148 - 0.34f);
                        let _e372 = sqrt(((_e367 * _e367) + (_e368 * _e368)));
                        let _e373 = (_e148 + -0.16f);
                        let _e374 = (_e373 * 2.7777777f);
                        let _e377 = ((_e373 * 25f) - (_e151 * 0.2f));
                        let _e381 = select(_e374, 0f, (_e374 < 0f));
                        let _e390 = ((_e372 - 0.205f) * -99.99995f);
                        let _e392 = select(_e390, 0f, (_e390 < 0f));
                        let _e394 = select(_e392, 1f, (_e392 > 1f));
                        let _e401 = (((_e394 * _e394) * (3f - (2f * _e394))) * select(1f, select(1f, 0f, ((_e377 - floor(_e377)) < (0.12f + (0.35f * (1f - select(_e381, 1f, (_e381 > 1f))))))), (_e368 > -0.02f)));
                        let _e403 = ((_e148 + -0.14f) * 2.5f);
                        let _e405 = select(_e403, 0f, (_e403 < 0f));
                        let _e407 = select(_e405, 1f, (_e405 > 1f));
                        let _e434 = (1f / (1f + pow((abs((_e372 - 0.2f)) * 7f), 2f)));
                        phi_4059_ = type_17(((_e365.member + (((_e166.x + ((_e178.x - _e166.x) * _e407)) - _e365.member) * _e401)) + ((_e178.x * _e434) * 0.18f)), ((_e365.member_1 + (((_e166.y + ((_e178.y - _e166.y) * _e407)) - _e365.member_1) * _e401)) + ((_e178.y * _e434) * 0.18f)), ((_e365.member_2 + (((_e166.z + ((_e178.z - _e166.z) * _e407)) - _e365.member_2) * _e401)) + ((_e178.z * _e434) * 0.18f)));
                    } else {
                        let _e183 = (_e148 - 0.56f);
                        if (_e183 != _e183) {
                            phi_6187_ = true;
                        } else {
                            phi_6187_ = (0.002f >= _e183);
                        }
                        let _e187 = phi_6187_;
                        let _e188 = select(_e183, 0.002f, _e187);
                        let _e196 = (((_e144 - 0.5f) * (_e143 / f32(select(1u, _e136, (1u < _e136))))) * (0.06f / _e188));
                        let _e199 = ((0.12f / _e188) + (_e151 * 1.5f));
                        let _e208 = (0.00072f / _e188);
                        let _e209 = (0.47f - _e208);
                        let _e211 = (_e208 + 0.030000001f);
                        let _e212 = ((abs(((_e196 - floor(_e196)) - 0.5f)) - _e209) / _e211);
                        let _e214 = select(_e212, 0f, (_e212 < 0f));
                        let _e216 = select(_e214, 1f, (_e214 > 1f));
                        let _e222 = ((abs(((_e199 - floor(_e199)) - 0.5f)) - _e209) / _e211);
                        let _e224 = select(_e222, 0f, (_e222 < 0f));
                        let _e226 = select(_e224, 1f, (_e224 > 1f));
                        let _e231 = (((_e216 * _e216) * (3f - (2f * _e216))) + ((_e226 * _e226) * (3f - (2f * _e226))));
                        let _e233 = select(_e231, 0f, (_e231 < 0f));
                        let _e235 = select(_e233, 1f, (_e233 > 1f));
                        let _e237 = (1f - (0.0042f / _e188));
                        let _e239 = select(_e237, 0f, (_e237 < 0f));
                        let _e241 = select(_e239, 1f, (_e239 > 1f));
                        let _e245 = (_e183 * 3f);
                        let _e247 = select(_e245, 0f, (_e245 < 0f));
                        let _e249 = select(_e247, 1f, (_e247 > 1f));
                        phi_4059_ = type_17((((_e154.x + (((_e172.x * 0.12f) - _e154.x) * _e249)) + (((_e172.x * _e235) * _e241) * 1.4f)) + (((_e178.x * _e235) * _e241) * 0.25f)), (((_e154.y + (((_e172.y * 0.12f) - _e154.y) * _e249)) + (((_e172.y * _e235) * _e241) * 1.4f)) + (((_e178.y * _e235) * _e241) * 0.25f)), (((_e154.z + (((_e172.z * 0.12f) - _e154.z) * _e249)) + (((_e172.z * _e235) * _e241) * 1.4f)) + (((_e178.z * _e235) * _e241) * 0.25f)));
                    }
                    let _e446 = phi_4059_;
                    let _e453 = (1f / (1f + pow((abs(((_e148 - 0.56f) * 6f)) * 14f), 2f)));
                    let _e468 = ((_e116.y * _e127) + _e116.x);
                    if (_e468 < arrayLength((&global_3.member))) {
                    } else {
                        break;
                    }
                    global_3.member[_e468] = vec4<f32>((_e446.member + ((_e178.x * _e453) * 0.45f)), (_e446.member_1 + ((_e178.y * _e453) * 0.45f)), (_e446.member_2 + ((_e178.z * _e453) * 0.45f)), 1f);
                }
            }
            break;
        }
    }
    return;
}

@compute @workgroup_size(8, 8, 1) 
fn crt(@builtin(global_invocation_id) param: vec3<u32>) {
    global = param;
    function_();
}

@compute @workgroup_size(8, 8, 1) 
fn bars(@builtin(global_invocation_id) param_1: vec3<u32>) {
    global = param_1;
    function_1();
}

@compute @workgroup_size(8, 8, 1) 
fn pack(@builtin(global_invocation_id) param_2: vec3<u32>) {
    global = param_2;
    function_2();
}

@compute @workgroup_size(8, 8, 1) 
fn dither(@builtin(global_invocation_id) param_3: vec3<u32>) {
    global = param_3;
    function_3();
}

@compute @workgroup_size(8, 8, 1) 
fn plasma(@builtin(global_invocation_id) param_4: vec3<u32>) {
    global = param_4;
    function_4();
}

@compute @workgroup_size(8, 8, 1) 
fn tv_snow(@builtin(global_invocation_id) param_5: vec3<u32>) {
    global = param_5;
    function_5();
}

@compute @workgroup_size(8, 8, 1) 
fn negative(@builtin(global_invocation_id) param_6: vec3<u32>) {
    global = param_6;
    function_6();
}

@compute @workgroup_size(8, 8, 1) 
fn vignette(@builtin(global_invocation_id) param_7: vec3<u32>) {
    global = param_7;
    function_7();
}

@compute @workgroup_size(8, 8, 1) 
fn neon_grid(@builtin(global_invocation_id) param_8: vec3<u32>) {
    global = param_8;
    function_8();
}

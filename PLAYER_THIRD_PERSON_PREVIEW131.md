# Player third-person motion (preview.131)

Original additive movement inspired by the Punchy-style direction requested by
the user, not an exact port of the unavailable Douyin clip. Uses the native
entity render-state modifier for the local player and the documented
living_model_posed hook, after the engine's ordinary gait, item use and swing.
The local player's actual sprint, grounded, vehicle, vertical velocity and
used-hand state are captured once per player render state. No remote-player
input is inferred. The native walk phase and speed already include partial tick
interpolation, and crouch/sprint have bounded distinct stride strength. Jump
and fall use signed velocity rather than inventing a second walk cycle.
Five parent parts only are adjusted, with no second transforms on sleeves,
pants, jacket or hat. Only documented player/normal and slim main layers are
eligible; standing/crouching only; swimming, riding, upside-down, dead and
other poses retain native behavior. Item use preserves both native arm poses
and attack swing remains native (small bounded additive gait, never restarted).
The independent armor draw order and actual matching layer names are not yet
verified on iOS: chest-covered body and arms, leggings/boots-covered legs
are deliberately left unchanged; full armor keeps the native third-person
pose. No head/camera movement, world or input changes; YSM present disables
this layer. No new geometry/textures or per-frame persistent accumulation.
Six native unit tests cover gait variants, actual vertical input, use and armor
guards, idle/invalid data, parent/child pose editing and layer isolation.
WASM loader validation is not proof of iPad visual or FPS acceptance. Further
work: exact armor/equipment synchronization, full combat animation and device
testing; no claim of exact clip reproduction.

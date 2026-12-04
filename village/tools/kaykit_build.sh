#!/usr/bin/env bash
# Rebuilds the KayKit trial models in art/kaykit/ (KAYKIT-PLAN.md) from the
# unzipped free packs (CC0; assets/kaykit/LICENSE.md lists them). Pure Python,
# reads the pack files only.
# Usage (from village/): KAYKIT=<folder holding the unzipped packs> tools/kaykit_build.sh
#   $KAYKIT/kaykit-medieval-hexagon/x/KayKit_Medieval_Hexagon_Pack_1.0_FREE
#   $KAYKIT/kaykit-adventurers/x/KayKit_Adventurers_2.0_FREE
#   $KAYKIT/kaykit-character-animations/x/KayKit_Character_Animations_1.1
set -euo pipefail
cd "$(dirname "$0")/.."
: "${KAYKIT:?set KAYKIT to the folder holding the unzipped KayKit packs}"
HEX="$KAYKIT/kaykit-medieval-hexagon/x/KayKit_Medieval_Hexagon_Pack_1.0_FREE/Assets/gltf"
ADV="$KAYKIT/kaykit-adventurers/x/KayKit_Adventurers_2.0_FREE"
ANI="$KAYKIT/kaykit-character-animations/x/KayKit_Character_Animations_1.1/Animations/gltf/Rig_Medium"
OUT=art
mkdir -p "$OUT"
cp "$KAYKIT/kaykit-medieval-hexagon/x/KayKit_Medieval_Hexagon_Pack_1.0_FREE/Textures/hexagons_medieval.png" art/textures/hexagons_medieval.png
P="python3 -I -B tools/kaykit_compose.py"
B="$HEX/buildings"
D="$HEX/decoration"

# Buildings: the player's in blue, a raid camp's in red (the pack's team colours).
for team in blue red; do
  t=$([ $team = blue ] && echo "" || echo "_red")
  # Keep: wood (a timber hall), stone (a tower joined to a house), fortress, castle, gold castle.
  $P piece "$OUT/kk_keep_1$t.glb" "$B/$team/building_tavern_$team.gltf" "$D/props/crate_A_big.gltf@0.55,0,0.5" \
    "$D/props/barrel.gltf@-0.62,0,0.5" "$D/props/resource_lumber.gltf@0.62,0,-0.35,90" "$D/props/flag_$team.gltf@-0.45,0,-0.55"
  $P piece "$OUT/kk_keep_2$t.glb" "$B/$team/building_tower_A_$team.gltf@-0.38,0,-0.32,0,0.85" \
    "$B/$team/building_home_B_$team.gltf@0.4,0,0.35,-30" "$D/props/crate_A_small.gltf@-0.55,0,0.55" "$D/props/barrel.gltf@-0.35,0,0.65"
  $P piece "$OUT/kk_keep_3$t.glb" "$B/$team/building_barracks_$team.gltf" "$D/props/flag_$team.gltf@0.7,0,0.75"
  $P piece "$OUT/kk_keep_4$t.glb" "$B/$team/building_castle_$team.gltf"
  # Farm: a wheat field, then a windmill beside it.
  $P piece "$OUT/kk_farm_1$t.glb" "$B/neutral/building_grain.gltf" "$D/props/sack.gltf@0.55,0.38,0.5" "$D/props/wheelbarrow.gltf@-0.6,0.38,0.55,40"
  $P piece "$OUT/kk_farm_2$t.glb" "$B/neutral/building_grain.gltf" "$B/$team/building_windmill_$team.gltf@-0.35,0.38,-0.35,0,0.7"
  $P piece "$OUT/kk_mint$t.glb" "$B/$team/building_mine_$team.gltf"
  $P piece "$OUT/kk_treasury$t.glb" "$B/$team/building_market_$team.gltf"
  $P piece "$OUT/kk_barracks$t.glb" "$B/$team/building_archeryrange_$team.gltf" "$D/props/weaponrack.gltf@0.65,0,0.55,-45" "$D/props/target.gltf@-0.7,0,0.55,30"
  $P piece "$OUT/kk_watchtower$t.glb" "$B/$team/building_tower_base_$team.gltf"
  $P piece "$OUT/kk_wall_post$t.glb" "$B/$team/building_tower_base_$team.gltf@0,0,0,0,0.42"
done
# A wall run, one tile long (the pack's piece is two hex units).
$P piece "$OUT/kk_wall_straight.glb" "$B/neutral/wall_straight.gltf@0,0,0,0,0.5"
# Trees and rocks, sized like the set's (about a unit tall at scale 1).
$P piece "$OUT/kk_tree_1.glb" "$D/nature/tree_single_A.gltf@0,0.1,0,0,0.9"
$P piece "$OUT/kk_tree_2.glb" "$D/nature/tree_single_B.gltf@0,0.1,0,0,0.9"
$P piece "$OUT/kk_tree_3.glb" "$D/nature/trees_A_small.gltf@0,0,0,0,0.6"
$P piece "$OUT/kk_rock_1.glb" "$D/nature/rock_single_E.gltf@0,0,0,0,1.3"
$P piece "$OUT/kk_rock_2.glb" "$D/nature/rock_single_C.gltf@0,0,0,0,1.6"
$P piece "$OUT/kk_rock_3.glb" "$D/nature/rock_single_D.gltf@0,0,0,0,1.8"

# Characters: the shared Rig_Medium clips under the game's clip names.
CLIPS=(--clip "$ANI/Rig_Medium_General.glb:Idle_A=Idle" --clip "$ANI/Rig_Medium_MovementBasic.glb:Walking_A=Walking_A"
       --clip "$ANI/Rig_Medium_CombatMelee.glb:Melee_1H_Attack_Stab=1H_Melee_Attack_Stab"
       --clip "$ANI/Rig_Medium_General.glb:Hit_A=Hit_A" --clip "$ANI/Rig_Medium_General.glb:Death_A=Death_A")
$P character "$OUT/kk_knight.glb" "$ADV/Characters/gltf/Knight.glb" --texture art/textures/kk_knight.png "${CLIPS[@]}" \
  --hold "handslot.r=$ADV/Assets/gltf/sword_1handed.gltf" --hold "handslot.l=$ADV/Assets/gltf/shield_badge_color.gltf"
$P character "$OUT/kk_barbarian.glb" "$ADV/Characters/gltf/Barbarian.glb" --texture art/textures/kk_barbarian.png "${CLIPS[@]}" \
  --hold "handslot.r=$ADV/Assets/gltf/axe_1handed.gltf"
$P character "$OUT/kk_mage.glb" "$ADV/Characters/gltf/Mage.glb" --texture art/textures/kk_mage.png "${CLIPS[@]}" \
  --hold "handslot.r=$ADV/Assets/gltf/staff.gltf"
python3 -I tools/add_outline.py "$OUT"/kk_*.glb
ls -la "$OUT"/kk_*.glb

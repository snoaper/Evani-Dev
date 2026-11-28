//! Gather and craft: gather from grey resource nodes into an inventory and
//! craft new items from recipes. The start of a survival or crafting game.
//!
//! * The items, the resource nodes and the recipes are the starter's own
//!   JSON data ([`DATA`], `data/crafting.json`, read by [`Data::parse`]):
//!   nothing about them is written in code. That file is the shared
//!   default; a game with its own items and recipes passes its own data in
//!   ([`build_from`] through [`crate::build_with`]) instead of editing it.
//! * A resource node ([`Node`]) stands on the ground as a fixed grey box of
//!   its shape: a tall post gives wood, a low block stone, a small cube
//!   fibre. E (or the Gather button) on the node in reach and in front
//!   starts a gather: after the gather time the node gives its items, and
//!   while the button is held it gathers again. A node has a few uses (the
//!   pips on its top); a tall node used up tips over as a free box (it
//!   counts as knocked over), a low or a small one stays, spent.
//! * The inventory is data ([`Inventory`]): a fixed number of slots, each
//!   one item kind and a count up to the stack size. A full inventory
//!   gathers nothing more, and says so.
//! * A recipe ([`Recipe`]) turns inputs into outputs. Crafting the chosen
//!   recipe (C, or the Craft button) takes its inputs at once, waits the
//!   craft time and then puts its outputs in the inventory. A recipe whose
//!   inputs are not all there, or whose outputs would not fit, is refused in
//!   plain words ([`refusal`]). One thing at a time: no gathering while a
//!   craft runs, and no craft while a gather does.
//! * I (or the Bag button) opens the bag: the panel of slots drawn over the
//!   zone gets the recipes under it; Q and E (or the < and > buttons, or a
//!   tap or click on a recipe) choose. The pointer lock is given back while
//!   it is open, so the mouse can click it.
//! * Walking, standing on boxes and pushing them are Explore's
//!   ([`crate::foot`]), and so is the camera ([`crate::camera::ExploreCam`]).
//!   No tools that wear out, hunger, building or trading.
//!
//! Every value worth tuning is a parameter `<prefix>.crafting.<name>`:
//! `gather_time`, `uses_per_node`, `slot_count`, `stack_size`, `craft_time`
//! and `reach`, the walk, the tipping of a used-up post and the camera.

use evani_core::input::{ActionDef, ActionId, Input};
use evani_core::params::{F32Param, I32Param, ParamDef, ParamRegistry};
use evani_core::plugin::{PluginContext, PluginError};
use evani_core::touch::{Anchor, Button, Control, LookPad, Stick, StickMode, TouchControls, TouchLayout, Zone as TouchZone};
use evani_physics::bodies::{Body, V3};
use evani_physics::collide::trig::{cos, sin};
use evani_render::atlas::cell;
use evani_render::text::{self, TextStyle};
use evani_render::{MeshId, RenderWorld, Sprite};
use serde::Deserialize;

use crate::camera::{Cam, ExploreCam, FOV_Y, LOOK_PAD_SENSITIVITY, LookActions, Orbit, action, look_actions};
use crate::foot::{Foot, FootInput, Walker};
use crate::placeholder::{Frame, biped};
use crate::telemetry::Player;
use crate::zone::{BODY, MARK, Zone};
use crate::{Draw, Mechanic, Step, script_at, script_steps};

/// The starter's own data: its items, resource nodes and recipes.
pub const DATA: &str = include_str!("../data/crafting.json");
/// The data's `format`.
pub const FORMAT: &str = "evani-mechanics-crafting/1";
/// The most slots the bag can have (the `slot_count` parameter's top).
pub const MAX_SLOTS: usize = 16;
/// Where the biped starts: in the open ground behind the shared zone's
/// boxes, the resource nodes ahead of it.
pub const START: V3 = [0.0, 0.0, -16.0];
/// The first tag of the nodes' boxes in the zone (the zone's own free boxes
/// are tagged from 1).
pub const NODE_TAG: u32 = 100;

/// The shape of a resource node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// A tall post (wood): used up, it tips over as a free box.
    Tall,
    /// A low block (stone).
    Low,
    /// A small cube (fibre).
    Small,
}

impl Shape {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "tall" => Some(Self::Tall),
            "low" => Some(Self::Low),
            "small" => Some(Self::Small),
            _ => None,
        }
    }

    /// Its box's half sizes (m).
    pub fn half(self) -> V3 {
        match self {
            Self::Tall => [0.3, 1.2, 0.3],
            Self::Low => [0.8, 0.3, 0.6],
            Self::Small => [0.22, 0.22, 0.22],
        }
    }

    /// The word for it in a message ("the Stone block").
    pub fn word(self) -> &'static str {
        match self {
            Self::Tall => "post",
            Self::Low => "block",
            Self::Small => "cube",
        }
    }
}

/// One kind of item.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: String,
    /// As the bag and the messages show it.
    pub name: String,
    /// Its mark in a slot (0 black to 1 white).
    pub grey: f32,
}

/// Where a resource node stands and what it gives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeDef {
    /// The item it gives (an index into [`Data::items`]).
    pub item: usize,
    pub shape: Shape,
    /// Where it stands on the ground: (x, z) in metres.
    pub at: [f32; 2],
    /// Items one gather gives.
    pub gives: u32,
}

/// A recipe: inputs to outputs, each (item index, count).
#[derive(Debug, Clone, PartialEq)]
pub struct Recipe {
    pub id: String,
    pub name: String,
    pub inputs: Vec<(usize, u32)>,
    pub outputs: Vec<(usize, u32)>,
}

/// The items, nodes and recipes, read from the JSON data.
#[derive(Debug, Clone, PartialEq)]
pub struct Data {
    pub items: Vec<Item>,
    pub nodes: Vec<NodeDef>,
    pub recipes: Vec<Recipe>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawData {
    format: String,
    #[serde(default, rename = "about")]
    _about: String,
    items: Vec<RawItem>,
    nodes: Vec<RawNode>,
    recipes: Vec<RawRecipe>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawItem {
    id: String,
    name: String,
    #[serde(default = "mid_grey")]
    grey: f32,
}

fn mid_grey() -> f32 {
    0.6
}

fn one() -> u32 {
    1
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawNode {
    item: String,
    shape: String,
    at: [f32; 2],
    #[serde(default = "one")]
    gives: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRecipe {
    id: String,
    name: String,
    inputs: Vec<(String, u32)>,
    outputs: Vec<(String, u32)>,
}

impl Data {
    /// Read and check the data; what is wrong in plain words.
    pub fn parse(json: &str) -> Result<Self, String> {
        let w = |what: String| format!("crafting data (crates/evani-mechanics/data/crafting.json): {what}");
        let raw: RawData = serde_json::from_str(json).map_err(|e| w(format!("not valid: {e}")))?;
        if raw.format != FORMAT {
            return Err(w(format!("`format` is \"{}\", not \"{FORMAT}\"", raw.format)));
        }
        if raw.items.is_empty() {
            return Err(w("there are no items".into()));
        }
        let mut items: Vec<Item> = Vec::new();
        for i in raw.items {
            if i.id.trim().is_empty() || i.name.trim().is_empty() {
                return Err(w("an item needs an id and a name".into()));
            }
            if items.iter().any(|o| o.id == i.id) {
                return Err(w(format!("the item `{}` is listed twice", i.id)));
            }
            if !(0.0..=1.0).contains(&i.grey) {
                return Err(w(format!("the item `{}` has grey {}: it must be 0 to 1", i.id, i.grey)));
            }
            items.push(Item { id: i.id, name: i.name, grey: i.grey });
        }
        let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
        let find = |id: &str, whose: &str| ids.iter().position(|k| *k == id).ok_or_else(|| w(format!("{whose} names `{id}`, which is not an item (the items: {})", ids.join(", "))));
        let mut nodes = Vec::new();
        for (k, n) in raw.nodes.iter().enumerate() {
            let whose = format!("node {}", k + 1);
            let shape = Shape::parse(&n.shape).ok_or_else(|| w(format!("{whose} has the shape `{}`; the shapes are tall, low and small", n.shape)))?;
            let inside = |v: f32| v.is_finite() && v.abs() <= crate::zone::HALF - 1.0;
            if !inside(n.at[0]) || !inside(n.at[1]) {
                return Err(w(format!("{whose} stands at {:?}, outside the zone", n.at)));
            }
            if n.gives == 0 {
                return Err(w(format!("{whose} gives nothing (`gives` must be at least 1)")));
            }
            nodes.push(NodeDef { item: find(&n.item, &whose)?, shape, at: n.at, gives: n.gives });
        }
        let mut recipes: Vec<Recipe> = Vec::new();
        for r in raw.recipes {
            let whose = format!("the recipe `{}`", r.id);
            if r.id.trim().is_empty() || r.name.trim().is_empty() || recipes.iter().any(|o| o.id == r.id) {
                return Err(w(format!("{whose} needs an id of its own and a name")));
            }
            if r.inputs.is_empty() || r.outputs.is_empty() {
                return Err(w(format!("{whose} needs at least one input and one output")));
            }
            let parts = |list: &[(String, u32)]| -> Result<Vec<(usize, u32)>, String> {
                let mut out: Vec<(usize, u32)> = Vec::new();
                for (id, n) in list {
                    if *n == 0 {
                        return Err(w(format!("{whose} has a count of 0 for `{id}`")));
                    }
                    let i = find(id, &whose)?;
                    // The same item twice in one list counts once, added up.
                    match out.iter_mut().find(|p| p.0 == i) {
                        Some(p) => p.1 += n,
                        None => out.push((i, *n)),
                    }
                }
                Ok(out)
            };
            let (inputs, outputs) = (parts(&r.inputs)?, parts(&r.outputs)?);
            recipes.push(Recipe { id: r.id, name: r.name, inputs, outputs });
        }
        Ok(Self { items, nodes, recipes })
    }

    /// An item's name ("?" for an index it does not have).
    pub fn name(&self, item: usize) -> &str {
        self.items.get(item).map_or("?", |i| i.name.as_str())
    }

    /// "1 Wood and 2 Fibre" (with `more`: "1 more Wood and 2 more Fibre").
    pub fn list(&self, parts: &[(usize, u32)], more: bool) -> String {
        let each: Vec<String> = parts.iter().map(|(i, n)| format!("{n} {}{}", if more { "more " } else { "" }, self.name(*i))).collect();
        match each.split_last() {
            Some((last, [])) => last.clone(),
            Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
            None => String::new(),
        }
    }

    /// A recipe as the bag shows it: "Rope: 1 Wood + 2 Fibre -> 1 Rope".
    pub fn line(&self, r: &Recipe) -> String {
        let side = |p: &[(usize, u32)]| p.iter().map(|(i, n)| format!("{n} {}", self.name(*i))).collect::<Vec<_>>().join(" + ");
        format!("{}: {} -> {}", r.name, side(&r.inputs), side(&r.outputs))
    }
}

/// One slot's contents: an item kind and how many.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stack {
    pub item: usize,
    pub count: u32,
}

/// The inventory: a fixed number of slots, each empty or one item kind with
/// a count up to the stack size. Plain data.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Inventory {
    pub slots: Vec<Option<Stack>>,
    /// The most of one item a slot holds.
    pub stack: u32,
}

impl Inventory {
    /// Empty, with `slots` slots of `stack` each (at least one of each).
    pub fn new(slots: usize, stack: u32) -> Self {
        Self { slots: vec![None; slots.clamp(1, MAX_SLOTS)], stack: stack.max(1) }
    }

    /// How many of `item` it holds.
    pub fn count(&self, item: usize) -> u32 {
        self.slots.iter().flatten().filter(|s| s.item == item).map(|s| s.count).sum()
    }

    /// How many more of `item` fit: the rest of its own stacks and the
    /// empty slots.
    pub fn room(&self, item: usize) -> u32 {
        self.slots
            .iter()
            .map(|s| match s {
                None => self.stack,
                Some(s) if s.item == item => self.stack.saturating_sub(s.count),
                Some(_) => 0,
            })
            .sum()
    }

    /// Slots in use.
    pub fn used(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    /// Put `n` of `item` in: onto its own stacks first, then into the first
    /// empty slots. How many went in (all of them when [`Inventory::room`]
    /// was at least `n`).
    pub fn add(&mut self, item: usize, n: u32) -> u32 {
        let mut left = n;
        for s in self.slots.iter_mut().flatten().filter(|s| s.item == item) {
            let put = left.min(self.stack.saturating_sub(s.count));
            s.count += put;
            left -= put;
        }
        for s in self.slots.iter_mut().filter(|s| s.is_none()) {
            if left == 0 {
                break;
            }
            let put = left.min(self.stack);
            *s = Some(Stack { item, count: put });
            left -= put;
        }
        n - left
    }

    /// Take `n` of `item` out, from its last stack first (a slot it empties
    /// is free again). Nothing is taken, and false, when it holds fewer.
    pub fn take(&mut self, item: usize, n: u32) -> bool {
        if self.count(item) < n {
            return false;
        }
        let mut left = n;
        for slot in self.slots.iter_mut().rev() {
            if let Some(s) = slot
                && s.item == item
                && left > 0
            {
                let got = left.min(s.count);
                s.count -= got;
                left -= got;
                if s.count == 0 {
                    *slot = None;
                }
            }
        }
        true
    }

    /// The same items in `slots` slots of `stack` each (a parameter was
    /// changed): packed again in the order they were in. How many did not
    /// fit, and are gone.
    pub fn reshape(&mut self, slots: usize, stack: u32) -> u32 {
        let held: Vec<Stack> = self.slots.iter().flatten().copied().collect();
        *self = Self::new(slots, stack);
        held.iter().map(|s| s.count - self.add(s.item, s.count)).sum()
    }
}

/// Why a craft is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// Inputs it does not have: (item, how many more it needs).
    Missing(Vec<(usize, u32)>),
    /// Outputs that would not fit once the inputs are taken.
    NoRoom(Vec<(usize, u32)>),
}

/// Whether `inv` can craft `r`: the inventory with the inputs taken (the
/// outputs come once the craft time is over; they are sure to fit, since
/// nothing else goes in meanwhile), or why not.
pub fn check(inv: &Inventory, r: &Recipe) -> Result<Inventory, Refusal> {
    let missing: Vec<(usize, u32)> = r.inputs.iter().filter(|(i, n)| inv.count(*i) < *n).map(|(i, n)| (*i, n - inv.count(*i))).collect();
    if !missing.is_empty() {
        return Err(Refusal::Missing(missing));
    }
    let mut taken = inv.clone();
    for (i, n) in &r.inputs {
        taken.take(*i, *n);
    }
    let mut probe = taken.clone();
    let short: Vec<(usize, u32)> = r.outputs.iter().filter(|(i, n)| probe.add(*i, *n) < *n).copied().collect();
    if short.is_empty() { Ok(taken) } else { Err(Refusal::NoRoom(short)) }
}

/// A refused craft in plain words: "Can't craft Rope: it needs 2 more
/// Fibre." or "Can't craft Rope: no room in the bag for 1 Rope."
pub fn refusal(data: &Data, r: &Recipe, why: &Refusal) -> String {
    match why {
        Refusal::Missing(m) => format!("Can't craft {}: it needs {}.", r.name, data.list(m, true)),
        Refusal::NoRoom(o) => format!("Can't craft {}: no room in the bag for {}.", r.name, data.list(o, false)),
    }
}

/// A resource node in the zone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    pub def: NodeDef,
    /// Its box in the zone.
    pub body: usize,
    /// Gathers made from it.
    pub used: u32,
    /// A tall node used up: it is a free box now, and gives nothing more.
    pub felled: bool,
}

impl Node {
    /// Gathers it has left, of `uses`.
    pub fn left(&self, uses: u32) -> u32 {
        if self.felled { 0 } else { uses.saturating_sub(self.used) }
    }
}

/// The node in reach of a biped at `pos` facing `yaw`: within `reach` of the
/// node's side (so a wide block and a small cube are in reach from as near)
/// and in front; the nearest when there are several. A spent node still
/// counts (gathering from it says it is used up); a felled one does not.
pub fn in_reach(nodes: &[Node], pos: V3, yaw: f32, reach: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, n) in nodes.iter().enumerate().filter(|(_, n)| !n.felled) {
        let half = n.def.shape.half();
        let (dx, dz) = (n.def.at[0] - pos[0], n.def.at[1] - pos[2]);
        let (ox, oz) = ((dx.abs() - half[0]).max(0.0), (dz.abs() - half[2]).max(0.0));
        let gap = (ox * ox + oz * oz).sqrt();
        let d = (dx * dx + dz * dz).sqrt();
        let facing = d < 0.3 || (dx * sin(yaw) + dz * cos(yaw)) / d > 0.5;
        if gap <= reach && facing && best.is_none_or(|b| gap < b.1) {
            best = Some((i, gap));
        }
    }
    best.map(|b| b.0)
}

/// What the biped is busy with: one thing at a time.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Work {
    #[default]
    Idle,
    /// Gathering from a node, `t` seconds in.
    Gather { node: usize, t: f32 },
    /// Crafting a recipe (its inputs are taken), `t` seconds in.
    Craft { recipe: usize, t: f32 },
}

/// The bag panel in CSS pixels from the top-left: where each slot and (with
/// the bag open) each recipe is drawn, and where a tap or click chooses one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Panel {
    pub slots: usize,
    pub recipes: usize,
    pub open: bool,
}

impl Panel {
    /// The panel's top-left corner.
    pub const AT: [f32; 2] = [16.0, 16.0];
    /// A cell's side, the gap between cells and the panel's edge (px).
    pub const CELL: f32 = 46.0;
    pub const GAP: f32 = 6.0;
    pub const PAD: f32 = 10.0;
    /// Cells in a row; more wrap onto the next.
    pub const COLUMNS: usize = 8;
    /// The height of the line naming the recipes (px).
    pub const LABEL: f32 = 22.0;

    fn rows(n: usize) -> usize {
        n.div_ceil(Self::COLUMNS).max(1)
    }

    fn cell(&self, i: usize, top: f32) -> [f32; 4] {
        let (row, col) = (i / Self::COLUMNS, i % Self::COLUMNS);
        let step = Self::CELL + Self::GAP;
        [Self::AT[0] + Self::PAD + col as f32 * step, top + row as f32 * step, Self::CELL, Self::CELL]
    }

    /// Slot `i`: [x, y, width, height].
    pub fn slot(&self, i: usize) -> [f32; 4] {
        self.cell(i, Self::AT[1] + Self::PAD)
    }

    fn recipes_top(&self) -> f32 {
        Self::AT[1] + Self::PAD + Self::rows(self.slots) as f32 * (Self::CELL + Self::GAP) + Self::LABEL
    }

    /// Recipe `i` (the bag open): [x, y, width, height].
    pub fn recipe(&self, i: usize) -> [f32; 4] {
        self.cell(i, self.recipes_top())
    }

    /// The recipe under point `p`, the bag open.
    pub fn recipe_at(&self, p: [f32; 2]) -> Option<usize> {
        let hit = |r: [f32; 4]| p[0] >= r[0] && p[0] <= r[0] + r[2] && p[1] >= r[1] && p[1] <= r[1] + r[3];
        (0..self.recipes).find(|i| self.open && hit(self.recipe(*i)))
    }

    /// The whole panel: [x, y, width, height].
    pub fn rect(&self) -> [f32; 4] {
        let cols = self.slots.max(if self.open { self.recipes } else { 0 }).clamp(1, Self::COLUMNS) as f32;
        let w = Self::PAD * 2.0 + cols * Self::CELL + (cols - 1.0) * Self::GAP;
        let rows = |n: usize| Self::rows(n) as f32 * (Self::CELL + Self::GAP) - Self::GAP;
        let mut h = Self::PAD * 2.0 + rows(self.slots);
        if self.open {
            h += Self::LABEL + Self::GAP + rows(self.recipes);
        }
        [Self::AT[0], Self::AT[1], w, h]
    }
}

/// The starter's values, as live parameters.
#[derive(Debug, Clone, Copy)]
struct Tune {
    gather_time: F32Param,
    uses: I32Param,
    slots: I32Param,
    stack: I32Param,
    craft_time: F32Param,
    reach: F32Param,
    walk: F32Param,
    accel: F32Param,
    turn: F32Param,
    mass: F32Param,
    log_mass: F32Param,
    fell_push: F32Param,
}

/// The values as numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Values {
    gather_time: f32,
    uses: u32,
    slots: usize,
    stack: u32,
    craft_time: f32,
    reach: f32,
    foot: Foot,
    log_mass: f32,
    fell_push: f32,
}

impl Tune {
    fn values(&self, r: &ParamRegistry) -> Values {
        let count = |p: I32Param, top: i32| r.i32(p).clamp(1, top) as u32;
        Values {
            gather_time: r.f32(self.gather_time).max(0.0),
            uses: count(self.uses, 99),
            slots: count(self.slots, MAX_SLOTS as i32) as usize,
            stack: count(self.stack, 999),
            craft_time: r.f32(self.craft_time).max(0.0),
            reach: r.f32(self.reach),
            foot: Foot { walk: r.f32(self.walk), run: r.f32(self.walk), accel: r.f32(self.accel), turn: r.f32(self.turn), mass: r.f32(self.mass), ..Foot::default() },
            log_mass: r.f32(self.log_mass),
            fell_push: r.f32(self.fell_push),
        }
    }
}

/// The actions.
#[derive(Debug, Clone, Copy)]
struct Actions {
    move_x: ActionId,
    move_y: ActionId,
    gather: ActionId,
    bag: ActionId,
    craft: ActionId,
    prev: ActionId,
    next: ActionId,
}

/// One step's asks, from the keys, the pad, touch or the script.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Ask {
    stick: [f32; 2],
    /// Gather went down this step, and is held.
    gather: bool,
    gathering: bool,
    bag: bool,
    craft: bool,
    prev: bool,
    next: bool,
    /// A recipe tapped or clicked in the open bag.
    pick: Option<usize>,
}

/// The starter's state.
pub struct Crafting {
    actions: Actions,
    look: LookActions,
    view: ExploreCam,
    tune: Tune,
    pub data: Data,
    pub walker: Walker,
    pub cam: Orbit,
    pub inventory: Inventory,
    pub nodes: Vec<Node>,
    pub work: Work,
    /// The bag is open.
    pub open: bool,
    /// The recipe C crafts.
    pub chosen: usize,
    /// The last thing it said, and for how much longer (s).
    pub said: String,
    said_for: f32,
    /// The node in reach, for the mark over it.
    near: Option<usize>,
    /// Since the start: gathers made, crafts made, refusals (a gather with
    /// the bag full, a craft without its inputs or room), tall nodes felled
    /// and items lost to a smaller bag.
    pub gathered: u32,
    pub crafted: u32,
    pub refused: u32,
    pub felled: u32,
    pub lost: u32,
    /// The inventory is made from the parameters at the first step after a
    /// reset.
    fresh: bool,
    /// The gather time and craft time last read (the bars are drawn against them).
    times: [f32; 2],
    /// Gathers each node has, as last read (its pips).
    uses: u32,
    fov: f32,
    look_at: f32,
}

/// The touch layout: a move stick, Explore's look pad and turn stick, a
/// Gather button to hold, Craft, Bag, < and > to choose, and pause. Every
/// action a key drives has a control here.
pub fn touch_layout() -> TouchLayout {
    TouchLayout::new()
        .stick(Stick::two_axis("move", "move_x", "move_y").dynamic(TouchZone::LEFT_HALF).at(Anchor::BottomLeft, 8.0, 16.0).label("Move"))
        .look_pad(LookPad::new("look", "aim_x", "aim_y").zone(TouchZone::RIGHT_HALF).sensitivity(LOOK_PAD_SENSITIVITY))
        .stick(Stick::two_axis("turn", "look_x", "look_y").fixed().at(Anchor::BottomRight, 24.0, 8.0).label("Turn"))
        .button(Button::hold("gather", "gather", "Gather").primary().at(Anchor::BottomRight, 4.0, 6.0))
        .button(Button::tap("craft", "craft", "Craft").at(Anchor::BottomRight, 4.0, 28.0))
        .button(Button::tap("bag", "bag", "Bag").at(Anchor::BottomRight, 4.0, 44.0))
        .button(Button::tap("next", "next", ">").at(Anchor::BottomRight, 20.0, 44.0))
        .button(Button::tap("prev", "prev", "<").at(Anchor::BottomRight, 36.0, 44.0))
        .pause("pause")
}

/// Whether a finger is on a control drawn at its own place (a button, the
/// fixed turn stick), so a tap there is not a tap on the bag. The move stick
/// and the look pad start wherever a finger lands in their half of the
/// screen: on a phone held sideways the open bag reaches below the top
/// quarter, into those halves, so a tap on a recipe starts one of them too
/// and must still pick the recipe.
pub fn on_pinned_control(t: &TouchControls) -> bool {
    t.layout().controls.iter().enumerate().any(|(c, control)| {
        t.is_held(c)
            && match control {
                Control::Button(_) => true,
                Control::Stick(s) => s.mode == StickMode::Fixed,
                _ => false,
            }
    })
}

/// Register the starter under `prefix` (parameters `<prefix>.crafting.*`)
/// with its own data ([`DATA`]).
pub fn build(kit: &mut PluginContext, prefix: &str) -> Result<Crafting, PluginError> {
    build_from(kit, prefix, Data::parse(DATA)?)
}

/// [`build`] with other data (a game's own items, nodes and recipes).
pub fn build_from(kit: &mut PluginContext, prefix: &str, data: Data) -> Result<Crafting, PluginError> {
    let actions = Actions {
        move_x: action(kit, ActionDef::axis("move_x", &["keys:KeyA/KeyD", "pad:axis:0"]), "Move left and right.")?,
        move_y: action(kit, ActionDef::axis("move_y", &["keys:KeyW/KeyS", "pad:axis:1"]), "Move forward and back.")?,
        gather: action(kit, ActionDef::button("gather", &["key:KeyE", "pad:button:2"]), "Gather from the node in reach and in front; hold to keep gathering (with the bag shut).")?,
        bag: action(kit, ActionDef::button("bag", &["key:KeyI", "pad:button:3"]), "Open or close the bag: the recipes under the slots.")?,
        craft: action(kit, ActionDef::button("craft", &["key:KeyC", "pad:button:1"]), "Craft the chosen recipe.")?,
        prev: action(kit, ActionDef::button("prev", &["key:KeyQ", "pad:button:4"]), "In the open bag: choose the recipe before.")?,
        // E chooses in the open bag and gathers with it shut.
        next: action(kit, ActionDef::button("next", &["key:KeyE", "pad:button:5"]), "In the open bag: choose the next recipe.")?,
    };
    let look = look_actions(kit)?;
    kit.touch_controls(touch_layout())?;
    let base = format!("{prefix}.crafting");
    let p = |n: &str| format!("{base}.{n}");
    let tune = Tune {
        gather_time: kit.param_f32(ParamDef::f32(&p("gather_time"), 0.75).range(0.05, 5.0).unit("s").describe("How long one gather takes"))?,
        uses: kit.param_i32(ParamDef::i32(&p("uses_per_node"), 4).range(1.0, 99.0).step(1.0).unit("gathers").describe("How many times a node can be gathered from before it is used up (a used-up tall node tips over)"))?,
        slots: kit.param_i32(ParamDef::i32(&p("slot_count"), 8).range(1.0, MAX_SLOTS as f32).step(1.0).unit("slots").describe("How many slots the bag has (fewer: what does not fit is lost)"))?,
        stack: kit.param_i32(ParamDef::i32(&p("stack_size"), 10).range(1.0, 999.0).step(1.0).unit("items").describe("The most of one item a slot holds"))?,
        craft_time: kit.param_f32(ParamDef::f32(&p("craft_time"), 1.5).range(0.05, 10.0).unit("s").describe("How long crafting one recipe takes, once its inputs are taken"))?,
        reach: kit.param_f32(ParamDef::f32(&p("reach"), 1.5).range(0.3, 5.0).unit("m").describe("How near the side of a node the biped must be to gather from it"))?,
        walk: kit.param_f32(ParamDef::f32(&p("walk_speed"), 4.0).range(0.5, 12.0).unit("m/s").describe("Walking speed"))?,
        accel: kit.param_f32(ParamDef::f32(&p("accel"), 30.0).range(2.0, 120.0).unit("m/s2").describe("How fast it reaches its speed and stops"))?,
        turn: kit.param_f32(ParamDef::f32(&p("turn_rate"), 12.0).range(1.0, 40.0).unit("rad/s").describe("How fast it turns to face where it goes"))?,
        mass: kit.param_f32(ParamDef::f32(&p("mass"), 70.0).range(5.0, 300.0).unit("kg").describe("Its weight against the boxes it pushes"))?,
        log_mass: kit.param_f32(ParamDef::f32(&p("log_mass"), 20.0).range(1.0, 300.0).unit("kg").describe("The weight of a used-up tall node once it is a free box"))?,
        fell_push: kit.param_f32(ParamDef::f32(&p("fell_push"), 30.0).range(0.0, 300.0).unit("N s").describe("The push at its top, away from the biped, that tips a used-up tall node over"))?,
    };
    let cam = Cam::default();
    let mut c = Crafting {
        actions,
        look,
        view: ExploreCam::register(kit, &base, cam)?,
        tune,
        data,
        walker: Walker::at(START, 0.0),
        cam: Orbit::behind(focus(START, cam.look_height), 0.0),
        inventory: Inventory::new(8, 10),
        nodes: Vec::new(),
        work: Work::Idle,
        open: false,
        chosen: 0,
        said: String::new(),
        said_for: 0.0,
        near: None,
        gathered: 0,
        crafted: 0,
        refused: 0,
        felled: 0,
        lost: 0,
        fresh: true,
        times: [0.75, 1.5],
        uses: 4,
        fov: FOV_Y,
        look_at: cam.look_height,
    };
    c.restart();
    Ok(c)
}

fn focus(feet: V3, look_at: f32) -> V3 {
    [feet[0], feet[1] + look_at, feet[2]]
}

/// One run of the script: the stick and the buttons (Gather held; the
/// others pressed on the step they are set).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Auto {
    x: f32,
    y: f32,
    gather: bool,
    bag: bool,
    craft: bool,
}

const REST: Auto = Auto { x: 0.0, y: 0.0, gather: false, bag: false, craft: false };
const GATHER: Auto = Auto { gather: true, ..REST };
const BAG: Auto = Auto { bag: true, ..REST };
const CRAFT: Auto = Auto { craft: true, ..REST };

/// The automatic run (the start camera stands still, so the stick is the
/// world's: x 1 is -x, y -1 is +z): walk to the tall post and hold Gather
/// until its four uses are gathered and it tips over; try to craft a rope
/// (refused: no fibre yet); walk to the fibre cube and gather twice; open
/// the bag and craft one rope. It ends with 3 Wood and 1 Rope.
const SCRIPT: &[(u32, Auto)] = &[
    (20, REST),
    // To the post at (-4, -10), from the south-east.
    (88, Auto { x: 0.539, y: -0.842, ..REST }),
    (12, REST),
    (200, GATHER),
    (40, REST),
    (1, CRAFT),
    (20, REST),
    // East to the fibre cube at (3, -11).
    (76, Auto { x: -1.0, y: 0.06, ..REST }),
    (12, REST),
    (1, GATHER),
    (55, REST),
    (1, GATHER),
    (55, REST),
    (1, BAG),
    (20, REST),
    (1, CRAFT),
    (110, REST),
];

impl Crafting {
    /// The biped, the camera, the nodes' state, the bag and the counts back
    /// at the start; the inventory is made at the next step.
    fn restart(&mut self) {
        self.walker = Walker::at(START, 0.0);
        self.cam = Orbit::behind(focus(START, self.look_at), 0.0);
        self.work = Work::Idle;
        self.open = false;
        self.chosen = 0;
        self.said.clear();
        self.said_for = 0.0;
        self.near = None;
        (self.gathered, self.crafted, self.refused, self.felled, self.lost) = (0, 0, 0, 0, 0);
        self.fresh = true;
    }

    fn say(&mut self, words: String) {
        self.said = words;
        self.said_for = 4.0;
    }

    fn ask(&self, s: &Step<'_>) -> Ask {
        if let Some(step) = s.auto {
            let a = script_at(SCRIPT, step).unwrap_or_default();
            let before = step.checked_sub(1).and_then(|b| script_at(SCRIPT, b)).unwrap_or_default();
            return Ask { stick: [a.x, a.y], gather: a.gather && !before.gather, gathering: a.gather, bag: a.bag, craft: a.craft, ..Ask::default() };
        }
        let i = s.world.res::<Input>();
        let k = self.actions;
        // A tap or click on a recipe in the open bag (not on a touch control).
        let on_control = s.world.try_res::<TouchControls>().is_some_and(|t| on_pinned_control(&t));
        let pointer = i.primary_pointer();
        let panel = self.panel();
        let pick = if pointer.pressed && !on_control { panel.recipe_at(pointer.press_pos) } else { None };
        Ask {
            stick: [i.value(k.move_x).clamp(-1.0, 1.0), i.value(k.move_y).clamp(-1.0, 1.0)],
            gather: i.just_pressed(k.gather),
            gathering: i.down(k.gather),
            bag: i.just_pressed(k.bag),
            craft: i.just_pressed(k.craft),
            prev: i.just_pressed(k.prev),
            next: i.just_pressed(k.next),
            pick,
        }
    }

    /// The bag panel as it stands.
    pub fn panel(&self) -> Panel {
        Panel { slots: self.inventory.slots.len(), recipes: self.data.recipes.len(), open: self.open }
    }

    /// Start a gather from node `n` if it can be: `press` says the button
    /// went down this step. A held button goes on gathering; when it cannot,
    /// it says why once nothing else is being shown, and only a press counts
    /// as a refusal.
    fn start_gather(&mut self, n: usize, press: bool, v: &Values) {
        let Some(node) = self.nodes.get(n).copied() else { return };
        let item = self.data.name(node.def.item).to_string();
        let tell = press || self.said_for <= 0.0;
        if let Work::Craft { recipe, .. } = self.work {
            if tell {
                let name = self.data.recipes.get(recipe).map_or("", |r| r.name.as_str()).to_string();
                self.say(format!("Busy crafting {name}: wait for it."));
            }
        } else if node.left(v.uses) == 0 {
            if tell {
                self.say(format!("The {item} {} is used up.", node.def.shape.word()));
            }
        } else if self.inventory.room(node.def.item) < node.def.gives {
            self.refused += u32::from(press);
            if tell {
                self.say(format!("The bag is full: no room for {item}."));
            }
        } else if self.work == Work::Idle {
            self.work = Work::Gather { node: n, t: 0.0 };
            self.say(format!("Gathering {item}..."));
        }
    }

    /// A gather from node `n` is over: its items go in; a tall node used up
    /// tips over, away from the biped, as a free box.
    fn finish_gather(&mut self, n: usize, zone: &mut Zone, v: &Values) {
        let Some(node) = self.nodes.get_mut(n) else { return };
        node.used += 1;
        let def = node.def;
        let used_up = node.left(v.uses) == 0;
        if used_up && def.shape == Shape::Tall {
            node.felled = true;
            fell(zone, node.body, self.walker.pos, v.log_mass, v.fell_push);
            self.felled += 1;
        }
        let got = self.inventory.add(def.item, def.gives);
        self.gathered += 1;
        let item = self.data.name(def.item).to_string();
        let words = match (used_up, def.shape) {
            _ if got < def.gives => format!("+{got} {item}: the bag is full."),
            (true, Shape::Tall) => format!("+{got} {item}. The {item} post is used up and falls."),
            (true, s) => format!("+{got} {item}. The {item} {} is used up.", s.word()),
            (false, _) => format!("+{got} {item}"),
        };
        self.say(words);
    }

    /// Craft the chosen recipe if it can be: its inputs are taken now.
    fn start_craft(&mut self) {
        match self.work {
            Work::Gather { .. } => self.say("Busy gathering: wait for it.".to_string()),
            Work::Craft { recipe, .. } => {
                let name = self.data.recipes.get(recipe).map_or("", |r| r.name.as_str()).to_string();
                self.say(format!("Already crafting {name}."));
            }
            Work::Idle => {
                let Some(r) = self.data.recipes.get(self.chosen) else { return };
                match check(&self.inventory, r) {
                    Ok(taken) => {
                        let words = format!("Crafting {}...", r.name);
                        self.inventory = taken;
                        self.work = Work::Craft { recipe: self.chosen, t: 0.0 };
                        self.say(words);
                    }
                    Err(why) => {
                        let words = refusal(&self.data, r, &why);
                        self.refused += 1;
                        self.say(words);
                    }
                }
            }
        }
    }

    /// A craft is over: its outputs go in.
    fn finish_craft(&mut self, recipe: usize) {
        let Some(r) = self.data.recipes.get(recipe) else { return };
        let mut lost = 0;
        for (i, n) in &r.outputs {
            lost += n - self.inventory.add(*i, *n);
        }
        let words = format!("Made {}.", self.data.list(&r.outputs, false));
        self.crafted += 1;
        self.lost += lost;
        self.say(words);
    }
}

/// Node `i` of `zone`, a fixed box used up: it becomes a free box of `mass`
/// where it stands and is pushed at its top, away from `from`, so it tips.
pub fn fell(zone: &mut Zone, i: usize, from: V3, mass: f32, push: f32) {
    let Some(b) = zone.bodies.bodies.get_mut(i) else { return };
    *b = Body::dynamic(b.pos, b.half, mass).tagged(b.tag);
    let (dx, dz) = (b.pos[0] - from[0], b.pos[2] - from[2]);
    let d = (dx * dx + dz * dz).sqrt();
    let away = if d > 1e-3 { [dx / d, 0.0, dz / d] } else { [0.0, 0.0, 1.0] };
    let top = [b.pos[0], b.pos[1] + b.half[1] * 0.9, b.pos[2]];
    zone.bodies.apply_impulse(i, top, [away[0] * push, 0.0, away[2] * push]);
}

/// The keys the run report gives each slot: its item (an index into the
/// data's items, from 1; 0 empty) and its count.
const SLOT_KEYS: [[&str; 2]; MAX_SLOTS] = [
    ["slot1_item", "slot1_count"],
    ["slot2_item", "slot2_count"],
    ["slot3_item", "slot3_count"],
    ["slot4_item", "slot4_count"],
    ["slot5_item", "slot5_count"],
    ["slot6_item", "slot6_count"],
    ["slot7_item", "slot7_count"],
    ["slot8_item", "slot8_count"],
    ["slot9_item", "slot9_count"],
    ["slot10_item", "slot10_count"],
    ["slot11_item", "slot11_count"],
    ["slot12_item", "slot12_count"],
    ["slot13_item", "slot13_count"],
    ["slot14_item", "slot14_count"],
    ["slot15_item", "slot15_count"],
    ["slot16_item", "slot16_count"],
];

impl Mechanic for Crafting {
    fn id(&self) -> &'static str {
        "crafting"
    }

    fn reset(&mut self, zone: &mut Zone) {
        self.restart();
        // The nodes are fixed boxes standing on the ground.
        self.nodes = self
            .data
            .nodes
            .iter()
            .enumerate()
            .map(|(k, d)| {
                let half = d.shape.half();
                let body = zone.add(Body::fixed([d.at[0], half[1], d.at[1]], half).tagged(NODE_TAG + k as u32));
                Node { def: *d, body, used: 0, felled: false }
            })
            .collect();
    }

    fn step(&mut self, s: &mut Step<'_>) {
        let v = self.tune.values(&s.world.res::<ParamRegistry>());
        (self.times, self.uses) = ([v.gather_time, v.craft_time], v.uses);
        if self.fresh {
            self.inventory = Inventory::new(v.slots, v.stack);
            self.fresh = false;
        } else if self.inventory.slots.len() != v.slots || self.inventory.stack != v.stack {
            self.lost += self.inventory.reshape(v.slots, v.stack);
        }
        let ask = self.ask(s);
        let recipes = self.data.recipes.len().max(1);
        if ask.bag {
            self.open = !self.open;
        }
        if self.open {
            if ask.next {
                self.chosen = (self.chosen + 1) % recipes;
            }
            if ask.prev {
                self.chosen = (self.chosen + recipes - 1) % recipes;
            }
            if let Some(r) = ask.pick {
                self.chosen = r;
            }
        }

        let dir = self.cam.steer(ask.stick[0], ask.stick[1]);
        self.walker.step(s.zone, &FootInput { dir, ..FootInput::default() }, &v.foot, s.dt);
        self.near = in_reach(&self.nodes, self.walker.pos, self.walker.yaw, v.reach);

        // What it is busy with goes on.
        let work = self.work;
        match work {
            Work::Gather { node, .. } if self.near != Some(node) => {
                self.work = Work::Idle;
                let item = self.nodes.get(node).map_or("", |n| self.data.name(n.def.item)).to_string();
                self.say(format!("Stopped gathering {item}: it is out of reach."));
            }
            Work::Gather { node, t } if t + s.dt >= v.gather_time => {
                self.work = Work::Idle;
                self.finish_gather(node, s.zone, &v);
            }
            Work::Craft { recipe, t } if t + s.dt >= v.craft_time => {
                self.work = Work::Idle;
                self.finish_craft(recipe);
            }
            Work::Gather { node, t } => self.work = Work::Gather { node, t: t + s.dt },
            Work::Craft { recipe, t } => self.work = Work::Craft { recipe, t: t + s.dt },
            Work::Idle => {}
        }
        // E gathers only with the bag shut (open, it chooses).
        if !self.open && (ask.gather || ask.gathering) {
            match self.near {
                Some(n) => self.start_gather(n, ask.gather, &v),
                None if ask.gather => self.say("Nothing in reach to gather: walk up to a node and face it.".to_string()),
                None => {}
            }
        }
        if ask.craft {
            self.start_craft();
        }
        self.said_for = (self.said_for - s.dt).max(0.0);

        // No look input while the bag is open: a click on a recipe is also
        // the mouse-look button and would swing the view behind the panel.
        let look = if s.auto.is_some() || self.open { None } else { Some(&self.look) };
        (self.fov, self.look_at) = self.view.step(s.world, &mut self.cam, look, self.walker.pos, &s.zone.bodies, s.dt);
    }

    fn player(&self) -> Player {
        Player { pos: self.walker.pos, on_box: self.walker.on_box }
    }

    fn script_steps(&self) -> u32 {
        script_steps(SCRIPT)
    }

    fn free_pointer(&self) -> bool {
        self.open
    }

    fn draw(&self, d: &mut Draw<'_>) {
        d.rw.camera = self.cam.pose(self.fov);
        let w = &self.walker;
        biped(d.rw, &d.paint, w.pos, w.yaw, w.stride, w.speed(), !w.grounded);
        // On each standing node: a pip per gather it has left, or a dark cap
        // once it is spent; a mark over the one in reach.
        const FLAT: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
        for (n, node) in self.nodes.iter().enumerate().filter(|(_, n)| !n.felled) {
            let half = node.def.shape.half();
            let f = Frame::facing([node.def.at[0], 0.0, node.def.at[1]], 0.0);
            let top = half[1] * 2.0;
            let left = node.left(self.uses);
            if left == 0 {
                f.part(d.rw, &d.paint, MeshId::CUBE, [0.0, top + 0.02, 0.0], FLAT, [half[0] * 1.6, 0.04, half[2] * 1.6], MARK);
            }
            for k in 0..left.min(8) {
                let x = (k as f32 - (left.min(8) - 1) as f32 * 0.5) * 0.16;
                f.part(d.rw, &d.paint, MeshId::CUBE, [x, top + 0.07, 0.0], FLAT, [0.1, 0.1, 0.1], BODY);
            }
            if self.near == Some(n) {
                f.part(d.rw, &d.paint, MeshId::CONE, [0.0, top + 0.6, 0.0], [1.0, 0.0, 0.0, 0.0], [0.3, 0.3, 0.3], MARK);
            }
        }
        self.draw_bag(d.rw);
    }

    fn report(&self) -> Vec<(&'static str, f32)> {
        let mut r = vec![
            ("gathered", self.gathered as f32),
            ("crafted", self.crafted as f32),
            ("refused", self.refused as f32),
            ("felled", self.felled as f32),
            ("lost", self.lost as f32),
            ("slots_used", self.inventory.used() as f32),
            ("chosen", self.chosen as f32),
        ];
        for (slot, keys) in self.inventory.slots.iter().zip(SLOT_KEYS) {
            let (item, count) = slot.map_or((0.0, 0.0), |s| ((s.item + 1) as f32, s.count as f32));
            r.push((keys[0], item));
            r.push((keys[1], count));
        }
        r
    }
}

/// The panel's greys (linear) and its draw layers.
const PANEL_BACK: [f32; 4] = [0.06, 0.06, 0.06, 0.78];
const CELL_BACK: [f32; 4] = [0.18, 0.18, 0.18, 0.92];
const CHOSEN: [f32; 4] = [0.85, 0.85, 0.85, 0.95];
const INK: [f32; 4] = [0.92, 0.92, 0.92, 1.0];
const OUTLINE: [f32; 4] = [0.02, 0.02, 0.02, 1.0];

fn quad(rw: &mut RenderWorld, r: [f32; 4], color: [f32; 4], layer: i16) {
    rw.draw_sprite(Sprite { pos: [r[0] + r[2] * 0.5, r[1] + r[3] * 0.5], size: [r[2], r[3]], rotation: 0.0, cell: cell::SQUARE, color, layer });
}

fn grey(v: f32, alpha: f32) -> [f32; 4] {
    [v, v, v, alpha]
}

/// Words at `at`, at 20 px when they fit in the view's width and 10 px when
/// not; their height.
fn words(rw: &mut RenderWorld, at: [f32; 2], s: &str, layer: i16) -> f32 {
    let wide = rw.viewport_css[0];
    let mut style = TextStyle::new(20.0, INK);
    style.outline = Some(OUTLINE);
    if wide > 0.0 && at[0] + text::measure_in(rw, s, &style)[0] > wide - 8.0 {
        style.size_px = 10.0;
    }
    text::draw(rw, at, layer, s, &style);
    style.size_px + 4.0
}

impl Crafting {
    /// The bag: a grey panel of slots over the zone (each slot's item mark,
    /// name and count); open, the recipes under them with the chosen one
    /// lit and its line spelt out. Under it, what was last said, and a bar
    /// while a gather or a craft runs.
    fn draw_bag(&self, rw: &mut RenderWorld) {
        let panel = self.panel();
        quad(rw, panel.rect(), PANEL_BACK, 30);
        let small = |color| {
            let mut s = TextStyle::new(10.0, color);
            s.outline = Some(OUTLINE);
            s
        };
        let mark = |rw: &mut RenderWorld, r: [f32; 4], item: usize| {
            let g = self.data.items.get(item).map_or(0.5, |i| i.grey);
            quad(rw, [r[0] + 12.0, r[1] + 14.0, r[2] - 24.0, r[3] - 26.0], grey(g, 1.0), 32);
        };
        for (i, slot) in self.inventory.slots.iter().enumerate() {
            let r = panel.slot(i);
            quad(rw, r, CELL_BACK, 31);
            if let Some(s) = slot {
                mark(rw, r, s.item);
                text::draw(rw, [r[0] + 3.0, r[1] + 2.0], 33, self.data.name(s.item), &small(INK));
                let mut count = small(INK);
                count.align = text::Align::Right;
                text::draw(rw, [r[0] + r[2] - 3.0, r[1] + r[3] - 12.0], 33, &s.count.to_string(), &count);
            }
        }
        let rect = panel.rect();
        let mut y = rect[1] + rect[3] + 6.0;
        if self.open {
            let top = panel.recipe(0)[1];
            text::draw(rw, [Panel::AT[0] + Panel::PAD, top - Panel::LABEL + 4.0], 33, "Recipes (Q E or tap to choose, C to craft)", &small(INK));
            for (i, r) in self.data.recipes.iter().enumerate() {
                let cell = panel.recipe(i);
                if i == self.chosen {
                    quad(rw, [cell[0] - 3.0, cell[1] - 3.0, cell[2] + 6.0, cell[3] + 6.0], CHOSEN, 31);
                }
                quad(rw, cell, CELL_BACK, 32);
                if let Some((out, _)) = r.outputs.first() {
                    let g = self.data.items.get(*out).map_or(0.5, |i| i.grey);
                    quad(rw, [cell[0] + 12.0, cell[1] + 14.0, cell[2] - 24.0, cell[3] - 26.0], grey(g, 1.0), 33);
                }
                text::draw(rw, [cell[0] + 3.0, cell[1] + 2.0], 34, &r.name, &small(INK));
            }
            if let Some(r) = self.data.recipes.get(self.chosen) {
                y += words(rw, [Panel::AT[0], y], &self.data.line(r), 34);
            }
        }
        if self.said_for > 0.0 && !self.said.is_empty() {
            y += words(rw, [Panel::AT[0], y], &self.said, 34);
        }
        let share = match self.work {
            Work::Gather { t, .. } => Some(t / self.times[0].max(1e-3)),
            Work::Craft { t, .. } => Some(t / self.times[1].max(1e-3)),
            Work::Idle => None,
        };
        if let Some(share) = share {
            let bar = [Panel::AT[0], y + 2.0, 180.0, 10.0];
            quad(rw, bar, grey(0.08, 0.9), 33);
            quad(rw, [bar[0], bar[1], bar[2] * share.clamp(0.0, 1.0), bar[3]], grey(0.85, 0.9), 34);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone::Scene;

    const DT: f32 = 1.0 / 60.0;

    fn data() -> Data {
        Data::parse(DATA).unwrap()
    }

    fn item(d: &Data, id: &str) -> usize {
        d.items.iter().position(|i| i.id == id).unwrap()
    }

    #[test]
    fn the_items_nodes_and_recipes_are_read_from_the_starters_own_data() {
        let d = data();
        let names: Vec<&str> = d.items.iter().map(|i| i.name.as_str()).collect();
        assert_eq!(names, ["Wood", "Stone", "Fibre", "Rope", "Plank", "Slab"]);
        let shapes: Vec<(Shape, &str)> = d.nodes.iter().map(|n| (n.shape, d.name(n.item))).collect();
        assert_eq!(shapes, [(Shape::Tall, "Wood"), (Shape::Low, "Stone"), (Shape::Small, "Fibre")], "a tall box for wood, a low block for stone, a small cube for fibre");
        let rope = &d.recipes[0];
        assert_eq!(d.line(rope), "Rope: 1 Wood + 2 Fibre -> 1 Rope");
        // The shapes as the spec has them: tall, low, small.
        let (t, l, s) = (Shape::Tall.half(), Shape::Low.half(), Shape::Small.half());
        assert!(t[1] > 2.0 * t[0] && l[1] < l[0] && s[0] == s[1] && s[1] == s[2] && s[1] < l[1]);
    }

    #[test]
    fn data_that_is_wrong_is_refused_in_plain_words() {
        // Line ends as LF: a Windows checkout gives the data file CRLF, and the
        // unknown-field swap below spans a line end.
        let data = DATA.replace("\r\n", "\n");
        let bad = |from: &str, to: &str| {
            let changed = data.replace(from, to);
            assert_ne!(changed, data, "the test's swap `{from}` matched nothing");
            Data::parse(&changed).unwrap_err()
        };
        let e = bad("[\"fibre\", 2]", "[\"fibres\", 2]");
        assert!(e.contains("the recipe `rope` names `fibres`, which is not an item"), "{e}");
        let e = bad("\"shape\": \"low\"", "\"shape\": \"round\"");
        assert!(e.contains("the shapes are tall, low and small"), "{e}");
        let e = bad(FORMAT, "evani-mechanics-crafting/9");
        assert!(e.contains("`format`"), "{e}");
        let e = bad("[\"wood\", 2]", "[\"wood\", 0]");
        assert!(e.contains("a count of 0"), "{e}");
        let e = bad("\"gives\": 1 },\n    { \"item\": \"stone\"", "\"gives\": 1, \"colour\": 1 },\n    { \"item\": \"stone\"");
        assert!(e.contains("not valid"), "an unknown field: {e}");
    }

    #[test]
    fn a_slot_holds_one_item_kind_up_to_the_stack_size_and_a_full_bag_takes_nothing_more() {
        let mut inv = Inventory::new(2, 5);
        assert_eq!(inv.room(0), 10);
        assert_eq!(inv.add(0, 3), 3);
        assert_eq!(inv.add(1, 1), 1);
        assert_eq!(inv.slots, vec![Some(Stack { item: 0, count: 3 }), Some(Stack { item: 1, count: 1 })], "one kind a slot");
        // Item 0 fills its own stack to 5; there is no slot for more.
        assert_eq!((inv.room(0), inv.add(0, 4)), (2, 2));
        assert_eq!((inv.count(0), inv.room(0), inv.room(2)), (5, 0, 0), "full for item 0 and for a new kind");
        assert_eq!(inv.add(2, 1), 0, "a full bag takes nothing more");
        // Taking empties a slot, which is free again.
        assert!(!inv.take(1, 2), "it has only one");
        assert!(inv.take(1, 1) && inv.slots[1].is_none() && inv.room(2) == 5);
        // A smaller bag packs what it can and says what was lost.
        let mut inv = Inventory::new(3, 10);
        inv.add(0, 10);
        inv.add(1, 4);
        inv.add(0, 3);
        assert_eq!(inv.reshape(2, 6), 5, "13 of item 0 and 4 of item 1 into two stacks of 6: 12 of item 0 stay, the last one and the 4 of item 1 are lost");
        assert_eq!(inv.slots, vec![Some(Stack { item: 0, count: 6 }), Some(Stack { item: 0, count: 6 })]);
    }

    #[test]
    fn a_recipe_without_its_inputs_or_its_room_is_refused_in_plain_words() {
        let d = data();
        let (wood, fibre, rope) = (item(&d, "wood"), item(&d, "fibre"), item(&d, "rope"));
        let r = &d.recipes[0];
        let mut inv = Inventory::new(3, 10);
        inv.add(wood, 1);
        let why = check(&inv, r).unwrap_err();
        assert_eq!(refusal(&d, r, &why), "Can't craft Rope: it needs 2 more Fibre.");
        assert_eq!(refusal(&d, r, &check(&Inventory::new(3, 10), r).unwrap_err()), "Can't craft Rope: it needs 1 more Wood and 2 more Fibre.");
        // With them: the inputs are taken, the rope is not there yet.
        inv.add(fibre, 3);
        let taken = check(&inv, r).unwrap();
        assert_eq!((taken.count(wood), taken.count(fibre), taken.count(rope)), (0, 1, 0));
        // No room for the rope once the inputs are taken: two full slots,
        // and taking one fibre leaves its slot in use.
        let mut full = Inventory::new(2, 3);
        full.add(wood, 3);
        full.add(fibre, 3);
        let mut one_fibre = d.recipes[0].clone();
        one_fibre.inputs = vec![(fibre, 1)];
        assert_eq!(refusal(&d, &one_fibre, &check(&full, &one_fibre).unwrap_err()), "Can't craft Rope: no room in the bag for 1 Rope.");
        assert_eq!((full.count(wood), full.count(fibre)), (3, 3), "a refused craft takes nothing");
    }

    #[test]
    fn a_node_in_reach_is_measured_to_its_side_and_must_be_in_front() {
        let d = data();
        let nodes: Vec<Node> = d.nodes.iter().enumerate().map(|(k, def)| Node { def: *def, body: k, used: 0, felled: false }).collect();
        // 1 m south of the wide stone block's side (its half depth is 0.6), facing north (+z).
        let stone = [4.5, 0.0, -6.5 - 0.6 - 1.0];
        assert_eq!(in_reach(&nodes, stone, 0.0, 1.5), Some(1));
        assert_eq!(in_reach(&nodes, stone, core::f32::consts::PI, 1.5), None, "its back to it");
        assert_eq!(in_reach(&nodes, stone, 0.0, 0.8), None, "out of reach");
        assert_eq!(in_reach(&nodes, START, 0.0, 1.5), None, "nothing at the start");
        let mut felled = nodes.clone();
        felled[1].felled = true;
        assert_eq!(in_reach(&felled, stone, 0.0, 1.5), None, "a felled node is a free box, not a node");
    }

    #[test]
    fn a_used_up_tall_node_tips_over_as_a_free_box_and_counts_as_knocked_over() {
        let d = data();
        let mut z = Zone::new(Scene::Shared);
        let post = d.nodes[0];
        let half = post.shape.half();
        let i = z.add(Body::fixed([post.at[0], half[1], post.at[1]], half));
        for _ in 0..120 {
            z.step(DT);
        }
        assert!(z.bodies.bodies[i].is_fixed() && z.knocked() == 0, "a node stands still");
        // Felled from the south-east: it falls to the north-west.
        fell(&mut z, i, [post.at[0] + 0.8, 0.0, post.at[1] - 1.0], 20.0, 30.0);
        for _ in 0..240 {
            z.step(DT);
        }
        let b = z.bodies.bodies[i];
        assert!(!b.is_fixed() && b.up()[1] < 0.3 && z.knocked() == 1, "it lies on its side: {b:?}");
        assert!(b.pos[0] < post.at[0] && b.pos[2] > post.at[1], "away from the biped: {:?}", b.pos);
    }

    #[test]
    fn a_tap_or_click_on_a_recipe_chooses_it_only_with_the_bag_open() {
        let p = Panel { slots: 8, recipes: 3, open: true };
        for i in 0..3 {
            let r = p.recipe(i);
            assert_eq!(p.recipe_at([r[0] + r[2] * 0.5, r[1] + r[3] * 0.5]), Some(i));
            let s = p.slot(i);
            assert_eq!(p.recipe_at([s[0] + 4.0, s[1] + 4.0]), None, "a slot is not a recipe");
        }
        let rect = p.rect();
        let last = p.recipe(2);
        assert!(last[1] + last[3] <= rect[1] + rect[3] && p.slot(7)[0] + p.slot(7)[2] <= rect[0] + rect[2], "the cells are inside the panel: {rect:?}");
        assert!(rect[0] + rect[2] < 700.0 - 16.0, "it fits a half window: {rect:?}");
        let shut = Panel { open: false, ..p };
        assert_eq!(shut.recipe_at([last[0] + 2.0, last[1] + 2.0]), None);
        // Sixteen slots wrap onto a second row.
        let big = Panel { slots: 16, recipes: 3, open: true };
        assert!(big.slot(8)[1] > big.slot(7)[1] && big.recipe(0)[1] > big.slot(15)[1] + Panel::CELL);
    }
}

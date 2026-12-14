//! Geometric Intermediate Representation (G-IR/2.0) + Статичен `Ⱅ` (Тврьдо) Верификатор за ЯАRc / YARc.

use crate::ast::*;
use crate::glyph::YarcOp;
use crate::lexer::Span;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone)]
pub struct GirNode {
    pub id: String,
    pub op: YarcOp,
    pub param: String,
    pub expr: Option<Expr>,
    pub tvrdo_proof: Option<Expr>,
    pub sender_ai: u32,
    pub receiver_ai: u32,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct GirEdge {
    pub from: String,
    pub to: String,
    pub kind: WireKind,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct GirGraph {
    pub module_name: String,
    pub nodes: Vec<GirNode>,
    pub edges: Vec<GirEdge>,
    pub consts: BTreeMap<String, f64>,
    pub topo_order: Vec<String>,
    pub gematria_checksum: u64,
    pub tvrdo_verified_count: usize,
    pub synapse_count: usize,
}

impl GirGraph {
    pub fn compile_module(module: &ModuleDecl) -> Result<Self, String> {
        let mut consts: BTreeMap<String, f64> = BTreeMap::new();
        let mut nodes: Vec<GirNode> = Vec::new();
        let mut names: BTreeSet<String> = BTreeSet::new();
        let mut edges: Vec<GirEdge> = Vec::new();
        let mut global_proofs: Vec<(Expr, Span)> = Vec::new();
        let mut synapse_count = 0usize;

        // 1. Покой (`Ⱂ`) константи — неизменност
        for item in &module.items {
            if let Item::Const { name, value, span } = item {
                if consts.contains_key(name) {
                    return Err(format!("POKOI_IMMUTABILITY [ред {}]: Константата '{}' не може да се предефинира!", span.line, name));
                }
                let v = eval_f64(value, &consts)
                    .map_err(|e| format!("POKOI_CONST_EVAL [ред {}]: {}", span.line, e))?;
                consts.insert(name.clone(), v);
            }
        }

        // 2. Възли и канали
        for item in &module.items {
            match item {
                Item::Const { .. } => {}
                Item::Source { name, value, span } => {
                    ensure_unique(&mut names, name, *span)?;
                    nodes.push(GirNode {
                        id: name.clone(),
                        op: YarcOp::Az,
                        param: String::new(),
                        expr: Some(value.clone()),
                        tvrdo_proof: None,
                        sender_ai: 0,
                        receiver_ai: 0,
                        span: *span,
                    });
                }
                Item::Vede { name, param, tvrdo_proof, expr, span } => {
                    ensure_unique(&mut names, name, *span)?;
                    nodes.push(GirNode {
                        id: name.clone(),
                        op: YarcOp::Vede,
                        param: param.clone(),
                        expr: Some(expr.clone()),
                        tvrdo_proof: tvrdo_proof.clone(),
                        sender_ai: 0,
                        receiver_ai: 0,
                        span: *span,
                    });
                }
                Item::Dobro { name, param, cond, span } => {
                    ensure_unique(&mut names, name, *span)?;
                    nodes.push(GirNode {
                        id: name.clone(),
                        op: YarcOp::Dobro,
                        param: param.clone(),
                        expr: Some(cond.clone()),
                        tvrdo_proof: None,
                        sender_ai: 0,
                        receiver_ai: 0,
                        span: *span,
                    });
                }
                Item::Mislite { name, param, prompt, span } => {
                    ensure_unique(&mut names, name, *span)?;
                    nodes.push(GirNode {
                        id: name.clone(),
                        op: YarcOp::Mislite,
                        param: param.clone(),
                        expr: Some(prompt.clone()),
                        tvrdo_proof: None,
                        sender_ai: 0,
                        receiver_ai: 0,
                        span: *span,
                    });
                }
                Item::SynapseNode { name, param, sender_ai, receiver_ai, expr, span } => {
                    ensure_unique(&mut names, name, *span)?;
                    synapse_count += 1;
                    nodes.push(GirNode {
                        id: name.clone(),
                        op: YarcOp::Synapse,
                        param: param.clone(),
                        expr: Some(expr.clone()),
                        tvrdo_proof: None,
                        sender_ai: *sender_ai,
                        receiver_ai: *receiver_ai,
                        span: *span,
                    });
                }
                Item::Glagoli { name, param, span } => {
                    ensure_unique(&mut names, name, *span)?;
                    nodes.push(GirNode {
                        id: name.clone(),
                        op: YarcOp::Glagoli,
                        param: param.clone(),
                        expr: None,
                        tvrdo_proof: None,
                        sender_ai: 0,
                        receiver_ai: 0,
                        span: *span,
                    });
                }
                Item::TvrdoAssert { condition, span } => global_proofs.push((condition.clone(), *span)),
                Item::Edge { from, to, kind, span } => {
                    if *kind == WireKind::Synapse { synapse_count += 1; }
                    edges.push(GirEdge { from: from.clone(), to: to.clone(), kind: *kind, span: *span });
                }
            }
        }

        // 3. Проверка на каналите
        for e in &edges {
            if !names.contains(&e.from) {
                return Err(format!("ARC_DANGLING_SRC [ред {}]: Несъществуващ възел '{}'", e.span.line, e.from));
            }
            if !names.contains(&e.to) {
                return Err(format!("ARC_DANGLING_DST [ред {}]: Несъществуващ възел '{}'", e.span.line, e.to));
            }
        }

        // 4. Топологичен ред (Алгоритъм на Кан — Fail-Closed при цикъл)
        let topo_order = topo_sort(&nodes, &edges)?;

        // 5. Статична формална верификация `Ⱅ` (Тврьдо)
        let mut static_env = consts.clone();
        let mut tvrdo_verified_count = 0usize;

        for n in &nodes {
            if n.op == YarcOp::Az {
                if let Some(ex) = &n.expr {
                    if let Ok(v) = eval_f64(ex, &static_env) {
                        static_env.insert(n.id.clone(), v);
                    }
                }
            }
        }

        for (proof, span) in &global_proofs {
            let v = eval_f64(proof, &static_env)
                .map_err(|e| format!("TVRDO_UNPROVABLE [ред {}]: {}", span.line, e))?;
            if !v.is_finite() || v == 0.0 {
                return Err(format!("FAIL-CLOSED [TVRDO_VIOLATION | ред {}]: Нарушено глобално доказателство 'Ⱅ'!", span.line));
            }
            tvrdo_verified_count += 1;
        }

        let node_map: BTreeMap<&str, &GirNode> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();
        let mut static_vals: BTreeMap<String, f64> = BTreeMap::new();

        for id in &topo_order {
            let node = node_map[id.as_str()];
            if node.op == YarcOp::Az {
                if let Some(v) = static_env.get(&node.id) {
                    static_vals.insert(node.id.clone(), *v);
                }
                continue;
            }
            if let Some(edge) = edges.iter().find(|e| e.to == *id) {
                if let Some(&inp) = static_vals.get(&edge.from) {
                    let mut env = static_env.clone();
                    env.insert("x".into(), inp);
                    env.insert("вход".into(), inp);
                    if !node.param.is_empty() {
                        env.insert(node.param.clone(), inp);
                    }
                    if let Some(proof) = &node.tvrdo_proof {
                        let ok = eval_f64(proof, &env)
                            .map_err(|e| format!("TVRDO_PROOF_ERR [ред {}]: {}", node.span.line, e))?;
                        if !ok.is_finite() || ok == 0.0 {
                            return Err(format!(
                                "FAIL-CLOSED [TVRDO_VIOLATION | ред {}]: Възел '{}' отхвърли невалиден вход {} от '{}' още в compile-time!",
                                node.span.line, node.id, inp, edge.from
                            ));
                        }
                        tvrdo_verified_count += 1;
                    }
                    if let Some(ex) = &node.expr {
                        if let Ok(out) = eval_f64(ex, &env) {
                            let val = if node.op == YarcOp::Dobro {
                                if out != 0.0 { inp } else { f64::NAN }
                            } else {
                                out
                            };
                            static_vals.insert(node.id.clone(), val);
                        }
                    } else {
                        static_vals.insert(node.id.clone(), inp);
                    }
                }
            }
        }

        // 6. Криптографски каноничен SipHash-2-4 G-IR структурен печат (покрива модул, константи, възли, канали и AI ID)
        let mut sh = crate::synapse::SipHasher24::new(0x2C00_5941_5243_0100, 0x9E37_79B9_7F4A_7C15);
        for b in module.name.as_bytes() {
            sh.absorb_u64(*b as u64);
        }
        for (k, v) in &consts {
            sh.absorb_u64(k.len() as u64);
            sh.absorb_u64(v.to_bits());
        }
        for n in &nodes {
            sh.absorb_u64(((n.op as u64) << 32) | (n.op.gematria() as u64));
            sh.absorb_u64(((n.sender_ai as u64) << 32) | (n.receiver_ai as u64));
            sh.absorb_u64(n.tvrdo_proof.is_some() as u64);
            for b in n.id.as_bytes() {
                sh.absorb_u64(*b as u64);
            }
        }
        for e in &edges {
            let w = match e.kind {
                WireKind::Arc => YarcOp::Slovo.gematria() as u64,
                WireKind::Synapse => YarcOp::Synapse.gematria() as u64,
            };
            sh.absorb_u64(w ^ (e.from.len() as u64) ^ ((e.to.len() as u64) << 16));
        }
        let checksum = sh.finish((nodes.len() + edges.len()) as u64);

        Ok(GirGraph {
            module_name: module.name.clone(),
            nodes,
            edges,
            consts,
            topo_order,
            gematria_checksum: checksum,
            tvrdo_verified_count,
            synapse_count,
        })
    }

    pub fn node_by_id(&self, id: &str) -> Option<&GirNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
}

fn ensure_unique(names: &mut BTreeSet<String>, name: &str, span: Span) -> Result<(), String> {
    if !names.insert(name.to_string()) {
        return Err(format!("DUPLICATE_NODE [ред {}]: Дублиран възел '{}'", span.line, name));
    }
    Ok(())
}

fn topo_sort(nodes: &[GirNode], edges: &[GirEdge]) -> Result<Vec<String>, String> {
    let mut deg: BTreeMap<String, usize> = BTreeMap::new();
    let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in nodes {
        deg.insert(n.id.clone(), 0);
        adj.insert(n.id.clone(), Vec::new());
    }
    for e in edges {
        adj.get_mut(&e.from).unwrap().push(e.to.clone());
        *deg.get_mut(&e.to).unwrap() += 1;
    }
    let mut q: VecDeque<String> = VecDeque::new();
    for n in nodes {
        if deg[&n.id] == 0 { q.push_back(n.id.clone()); }
    }
    let mut order = Vec::with_capacity(nodes.len());
    while let Some(u) = q.pop_front() {
        order.push(u.clone());
        for v in &adj[&u] {
            let d = deg.get_mut(v).unwrap();
            *d -= 1;
            if *d == 0 { q.push_back(v.clone()); }
        }
    }
    if order.len() != nodes.len() {
        return Err("FAIL-CLOSED [DAG_CYCLE_DETECTED]: Открит цикъл в реактивния граф!".into());
    }
    Ok(order)
}

pub fn eval_f64(expr: &Expr, env: &BTreeMap<String, f64>) -> Result<f64, String> {
    match expr {
        Expr::Int(i) => Ok(*i as f64),
        Expr::Float(f) => Ok(*f),
        Expr::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
        Expr::String(_) => Ok(1.0),
        Expr::Ident(k) => env.get(k).copied().ok_or_else(|| format!("Недефиниран символ '{}'", k)),
        Expr::Unary { op, expr } => {
            let v = eval_f64(expr, env)?;
            Ok(match op {
                UnaryOp::Neg => -v,
                UnaryOp::Not => if v == 0.0 { 1.0 } else { 0.0 },
            })
        }
        Expr::Binary { left, op, right } => {
            let a = eval_f64(left, env)?;
            let b = eval_f64(right, env)?;
            if !a.is_finite() || !b.is_finite() {
                return Err("FAIL-CLOSED [NAN_INF_SHIELD]: Забранена некрайна стойност (NaN/Inf)!".into());
            }
            match op {
                BinOp::Add => Ok(a + b),
                BinOp::Sub => Ok(a - b),
                BinOp::Mul => Ok(a * b),
                BinOp::Div => if !b.is_finite() || b.abs() < f64::EPSILON { Err("Забранено деление на 0!".into()) } else { Ok(a / b) },
                BinOp::Rem => if !b.is_finite() || b.abs() < f64::EPSILON { Err("Забранено деление на 0!".into()) } else { Ok(a % b) },
                BinOp::Eq => Ok(if (a - b).abs() < 1e-9 { 1.0 } else { 0.0 }),
                BinOp::NotEq => Ok(if (a - b).abs() >= 1e-9 { 1.0 } else { 0.0 }),
                BinOp::Lt => Ok(if a < b { 1.0 } else { 0.0 }),
                BinOp::Le => Ok(if a <= b { 1.0 } else { 0.0 }),
                BinOp::Gt => Ok(if a > b { 1.0 } else { 0.0 }),
                BinOp::Ge => Ok(if a >= b { 1.0 } else { 0.0 }),
                BinOp::And => Ok(if a != 0.0 && b != 0.0 { 1.0 } else { 0.0 }),
                BinOp::Or => Ok(if a != 0.0 || b != 0.0 { 1.0 } else { 0.0 }),
            }
        }
        Expr::Call { callee, args } => {
            let v = args.first().map(|a| eval_f64(a, env)).transpose()?.unwrap_or(0.0);
            match callee.as_str() {
                "abs" | "модул" => Ok(v.abs()),
                "sqrt" | "корен" => if v < 0.0 { Err("Корен от отрицателно число!".into()) } else { Ok(v.sqrt()) },
                "sin" => Ok(v.sin()),
                "cos" => Ok(v.cos()),
                other => Err(format!("Неизвестна функция '{}'", other)),
            }
        }
    }
}

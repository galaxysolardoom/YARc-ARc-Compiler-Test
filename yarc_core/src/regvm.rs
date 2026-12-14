//! Плоска 64-битова Регистрова Виртуална Машина (`YarcRegisterVM`).
//! За разлика от AST интерпретаторите (с BTreeMap и String търсения на всяка стъпка),
//! `YarcRegisterVM` компилира G-IR в плосък масив от байткод инструкции върху 32 регистъра на стека.
//! Нула heap алокации в горещия цикъл (Zero-Alloc Hot Path)!

use crate::ast::{BinOp, Expr, UnaryOp};
use crate::gir::GirGraph;
use crate::glyph::YarcOp;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy)]
pub enum Instr {
    LoadConst { dst: u8, val: f64 },
    Copy { dst: u8, src: u8 },
    Add { dst: u8, a: u8, b: u8 },
    Sub { dst: u8, a: u8, b: u8 },
    Mul { dst: u8, a: u8, b: u8 },
    Div { dst: u8, a: u8, b: u8 },
    Rem { dst: u8, a: u8, b: u8 },
    Neg { dst: u8, src: u8 },
    Not { dst: u8, src: u8 },
    Lt { dst: u8, a: u8, b: u8 },
    Le { dst: u8, a: u8, b: u8 },
    Gt { dst: u8, a: u8, b: u8 },
    Ge { dst: u8, a: u8, b: u8 },
    Eq { dst: u8, a: u8, b: u8 },
    NotEq { dst: u8, a: u8, b: u8 },
    And { dst: u8, a: u8, b: u8 },
    Or { dst: u8, a: u8, b: u8 },
    Abs { dst: u8, src: u8 },
    Sqrt { dst: u8, src: u8 },
    /// Формален гард `Ⱅ` (Тврьдо): прекратява Fail-Closed ако cond_reg == 0.0
    GuardTvrdo { cond_reg: u8 },
    /// Предикат `Ⰴ` (Добро): ако cond_reg != 0.0 -> dst = payload, иначе NaN
    SelectDobro { dst: u8, cond_reg: u8, payload_reg: u8 },
}

#[derive(Debug, Clone)]
pub struct CompiledBytecode {
    pub module_name: String,
    pub instructions: Vec<Instr>,
    pub input_reg: u8,
    pub default_input: f64,
    pub output_reg: u8,
    pub node_regs: BTreeMap<String, u8>,
}

struct RegAlloc {
    next: u8,
}

impl RegAlloc {
    fn new() -> Self { Self { next: 0 } }
    fn alloc(&mut self) -> Result<u8, String> {
        if self.next >= 32 {
            return Err("Надхвърлени 32 плоски регистъра в YarcRegisterVM".into());
        }
        let r = self.next;
        self.next += 1;
        Ok(r)
    }
}

impl CompiledBytecode {
    /// Компилира верифициран G-IR граф до плосък регистров байткод.
    pub fn compile(graph: &GirGraph) -> Result<Self, String> {
        let mut alloc = RegAlloc::new();
        let mut instrs = Vec::new();
        let mut node_regs: BTreeMap<String, u8> = BTreeMap::new();
        let mut input_reg: Option<u8> = None;
        let mut default_input: f64 = 0.0;
        let mut last_reg: u8 = 0;

        for id in &graph.topo_order {
            let node = graph.node_by_id(id).unwrap();
            let dst = alloc.alloc()?;
            node_regs.insert(node.id.clone(), dst);

            let incoming_reg = graph
                .edges
                .iter()
                .find(|e| e.to == node.id)
                .and_then(|e| node_regs.get(&e.from).copied());

            match node.op {
                YarcOp::Az => {
                    if input_reg.is_none() {
                        input_reg = Some(dst);
                        if let Some(ex) = &node.expr {
                            default_input = crate::gir::eval_f64(ex, &graph.consts).unwrap_or(0.0);
                        }
                    } else if let Some(ex) = &node.expr {
                        let r = emit_expr(ex, None, "", &graph.consts, &node_regs, &mut alloc, &mut instrs)?;
                        if r != dst { instrs.push(Instr::Copy { dst, src: r }); }
                    } else {
                        instrs.push(Instr::LoadConst { dst, val: 0.0 });
                    }
                }
                YarcOp::Vede | YarcOp::Synapse => {
                    let in_r = incoming_reg.ok_or_else(|| format!("Възел '{}' няма входящ канал", node.id))?;
                    if let Some(proof) = &node.tvrdo_proof {
                        let cond_r = emit_expr(proof, Some(in_r), &node.param, &graph.consts, &node_regs, &mut alloc, &mut instrs)?;
                        instrs.push(Instr::GuardTvrdo { cond_reg: cond_r });
                    }
                    if let Some(ex) = &node.expr {
                        let res_r = emit_expr(ex, Some(in_r), &node.param, &graph.consts, &node_regs, &mut alloc, &mut instrs)?;
                        if res_r != dst { instrs.push(Instr::Copy { dst, src: res_r }); }
                    } else {
                        instrs.push(Instr::Copy { dst, src: in_r });
                    }
                }
                YarcOp::Dobro => {
                    let in_r = incoming_reg.ok_or_else(|| format!("Добро възел '{}' няма вход", node.id))?;
                    let ex = node.expr.as_ref().unwrap();
                    let cond_r = emit_expr(ex, Some(in_r), &node.param, &graph.consts, &node_regs, &mut alloc, &mut instrs)?;
                    instrs.push(Instr::SelectDobro { dst, cond_reg: cond_r, payload_reg: in_r });
                }
                YarcOp::Mislite | YarcOp::Glagoli => {
                    let in_r = incoming_reg.unwrap_or(last_reg);
                    instrs.push(Instr::Copy { dst, src: in_r });
                }
                _ => {
                    instrs.push(Instr::LoadConst { dst, val: 0.0 });
                }
            }
            last_reg = dst;
        }

        Ok(CompiledBytecode {
            module_name: graph.module_name.clone(),
            instructions: instrs,
            input_reg: input_reg.unwrap_or(0),
            default_input,
            output_reg: last_reg,
            node_regs,
        })
    }

    /// Изпълнява един кадър (1 стойност) директно в 32-регистров стек с NaN/Inf защита.
    #[inline(always)]
    pub fn execute_one(&self, input_override: Option<f64>) -> Result<f64, &'static str> {
        let inp = input_override.unwrap_or(self.default_input);
        if !inp.is_finite() {
            return Err("FAIL-CLOSED [RegVM NaN/Inf Shield]: Входната стойност не е крайно число!");
        }
        let mut regs = [0.0f64; 32];
        regs[self.input_reg as usize] = inp;
        self.run_slice(&self.instructions, &mut regs)?;
        let out = regs[self.output_reg as usize];
        if !out.is_finite() && !out.is_nan() {
            return Err("FAIL-CLOSED [RegVM Inf Shield]: Преливане към безкрайност!");
        }
        Ok(out)
    }

    /// Изпълнява един кадър и връща стойностите на всички възли (за Touch Studio v3.0 / Wasm32).
    pub fn execute_with_trace(&self, input_override: Option<f64>) -> Result<(f64, BTreeMap<String, f64>), &'static str> {
        let inp = input_override.unwrap_or(self.default_input);
        if !inp.is_finite() {
            return Err("FAIL-CLOSED [RegVM NaN/Inf Shield]: Входната стойност не е крайно число!");
        }
        let mut regs = [0.0f64; 32];
        regs[self.input_reg as usize] = inp;
        self.run_slice(&self.instructions, &mut regs)?;
        let mut trace = BTreeMap::new();
        for (name, &reg_idx) in &self.node_regs {
            trace.insert(name.clone(), regs[reg_idx as usize]);
        }
        Ok((regs[self.output_reg as usize], trace))
    }

    /// Пакетно изпълнение върху непрекъснат SoA буфер (нула алокации!).
    #[inline]
    pub fn execute_batch(&self, inputs: &[f64], outputs: &mut [f64]) -> Result<usize, &'static str> {
        let len = inputs.len().min(outputs.len());
        let slice = &self.instructions;
        let in_reg = self.input_reg as usize;
        let out_reg = self.output_reg as usize;
        let mut regs = [0.0f64; 32];

        for i in 0..len {
            let inp = inputs[i];
            if !inp.is_finite() {
                return Err("FAIL-CLOSED [RegVM Batch NaN/Inf Shield]: Некрайна стойност в пакета!");
            }
            regs[in_reg] = inp;
            self.run_slice(slice, &mut regs)?;
            outputs[i] = regs[out_reg];
        }
        Ok(len)
    }

    #[inline(always)]
    fn run_slice(&self, instrs: &[Instr], regs: &mut [f64; 32]) -> Result<(), &'static str> {
        for &ins in instrs {
            match ins {
                Instr::LoadConst { dst, val } => regs[dst as usize] = val,
                Instr::Copy { dst, src } => regs[dst as usize] = regs[src as usize],
                Instr::Add { dst, a, b } => regs[dst as usize] = regs[a as usize] + regs[b as usize],
                Instr::Sub { dst, a, b } => regs[dst as usize] = regs[a as usize] - regs[b as usize],
                Instr::Mul { dst, a, b } => regs[dst as usize] = regs[a as usize] * regs[b as usize],
                Instr::Div { dst, a, b } => {
                    let denom = regs[b as usize];
                    if !denom.is_finite() || denom.abs() < f64::EPSILON {
                        return Err("FAIL-CLOSED [RegVM Div0/NaN]: Забранено деление на нула/NaN!");
                    }
                    regs[dst as usize] = regs[a as usize] / denom;
                }
                Instr::Rem { dst, a, b } => {
                    let denom = regs[b as usize];
                    if !denom.is_finite() || denom.abs() < f64::EPSILON {
                        return Err("FAIL-CLOSED [RegVM Rem0/NaN]: Забранено деление на нула/NaN!");
                    }
                    regs[dst as usize] = regs[a as usize] % denom;
                }
                Instr::Neg { dst, src } => regs[dst as usize] = -regs[src as usize],
                Instr::Not { dst, src } => regs[dst as usize] = if regs[src as usize] == 0.0 { 1.0 } else { 0.0 },
                Instr::Lt { dst, a, b } => regs[dst as usize] = if regs[a as usize] < regs[b as usize] { 1.0 } else { 0.0 },
                Instr::Le { dst, a, b } => regs[dst as usize] = if regs[a as usize] <= regs[b as usize] { 1.0 } else { 0.0 },
                Instr::Gt { dst, a, b } => regs[dst as usize] = if regs[a as usize] > regs[b as usize] { 1.0 } else { 0.0 },
                Instr::Ge { dst, a, b } => regs[dst as usize] = if regs[a as usize] >= regs[b as usize] { 1.0 } else { 0.0 },
                Instr::Eq { dst, a, b } => regs[dst as usize] = if (regs[a as usize] - regs[b as usize]).abs() < 1e-9 { 1.0 } else { 0.0 },
                Instr::NotEq { dst, a, b } => regs[dst as usize] = if (regs[a as usize] - regs[b as usize]).abs() >= 1e-9 { 1.0 } else { 0.0 },
                Instr::And { dst, a, b } => regs[dst as usize] = if regs[a as usize] != 0.0 && regs[b as usize] != 0.0 { 1.0 } else { 0.0 },
                Instr::Or { dst, a, b } => regs[dst as usize] = if regs[a as usize] != 0.0 || regs[b as usize] != 0.0 { 1.0 } else { 0.0 },
                Instr::Abs { dst, src } => regs[dst as usize] = regs[src as usize].abs(),
                Instr::Sqrt { dst, src } => regs[dst as usize] = regs[src as usize].sqrt(),
                Instr::GuardTvrdo { cond_reg } => {
                    let v = regs[cond_reg as usize];
                    if !v.is_finite() || v == 0.0 {
                        return Err("FAIL-CLOSED [Runtime Ⱅ Тврьдо]: Нарушен формален договор или NaN/Inf!");
                    }
                }
                Instr::SelectDobro { dst, cond_reg, payload_reg } => {
                    let c = regs[cond_reg as usize];
                    let p = regs[payload_reg as usize];
                    regs[dst as usize] = if c.is_finite() && c != 0.0 && p.is_finite() { p } else { f64::NAN };
                }
            }
        }
        Ok(())
    }
}

fn emit_expr(
    expr: &Expr,
    in_reg: Option<u8>,
    param_name: &str,
    consts: &BTreeMap<String, f64>,
    node_regs: &BTreeMap<String, u8>,
    alloc: &mut RegAlloc,
    out: &mut Vec<Instr>,
) -> Result<u8, String> {
    match expr {
        Expr::Int(i) => {
            let r = alloc.alloc()?;
            out.push(Instr::LoadConst { dst: r, val: *i as f64 });
            Ok(r)
        }
        Expr::Float(f) => {
            let r = alloc.alloc()?;
            out.push(Instr::LoadConst { dst: r, val: *f });
            Ok(r)
        }
        Expr::Bool(b) => {
            let r = alloc.alloc()?;
            out.push(Instr::LoadConst { dst: r, val: if *b { 1.0 } else { 0.0 } });
            Ok(r)
        }
        Expr::String(_) => {
            let r = alloc.alloc()?;
            out.push(Instr::LoadConst { dst: r, val: 1.0 });
            Ok(r)
        }
        Expr::Ident(name) => {
            if let Some(ir) = in_reg {
                if name == "x" || name == "вход" || name == "input" || name == param_name {
                    return Ok(ir);
                }
            }
            if let Some(&c) = consts.get(name) {
                let r = alloc.alloc()?;
                out.push(Instr::LoadConst { dst: r, val: c });
                return Ok(r);
            }
            if let Some(&nr) = node_regs.get(name) {
                return Ok(nr);
            }
            Err(format!("RegVM: Непознат идентификатор '{}'", name))
        }
        Expr::Unary { op, expr } => {
            let s = emit_expr(expr, in_reg, param_name, consts, node_regs, alloc, out)?;
            let d = alloc.alloc()?;
            out.push(match op {
                UnaryOp::Neg => Instr::Neg { dst: d, src: s },
                UnaryOp::Not => Instr::Not { dst: d, src: s },
            });
            Ok(d)
        }
        Expr::Binary { left, op, right } => {
            let a = emit_expr(left, in_reg, param_name, consts, node_regs, alloc, out)?;
            let b = emit_expr(right, in_reg, param_name, consts, node_regs, alloc, out)?;
            let d = alloc.alloc()?;
            let ins = match op {
                BinOp::Add => Instr::Add { dst: d, a, b },
                BinOp::Sub => Instr::Sub { dst: d, a, b },
                BinOp::Mul => Instr::Mul { dst: d, a, b },
                BinOp::Div => Instr::Div { dst: d, a, b },
                BinOp::Rem => Instr::Rem { dst: d, a, b },
                BinOp::Eq => Instr::Eq { dst: d, a, b },
                BinOp::NotEq => Instr::NotEq { dst: d, a, b },
                BinOp::Lt => Instr::Lt { dst: d, a, b },
                BinOp::Le => Instr::Le { dst: d, a, b },
                BinOp::Gt => Instr::Gt { dst: d, a, b },
                BinOp::Ge => Instr::Ge { dst: d, a, b },
                BinOp::And => Instr::And { dst: d, a, b },
                BinOp::Or => Instr::Or { dst: d, a, b },
            };
            out.push(ins);
            Ok(d)
        }
        Expr::Call { callee, args } => {
            let s = args.first()
                .map(|a| emit_expr(a, in_reg, param_name, consts, node_regs, alloc, out))
                .transpose()?
                .ok_or_else(|| format!("Функция '{}' изисква аргумент", callee))?;
            let d = alloc.alloc()?;
            match callee.as_str() {
                "abs" | "модул" => out.push(Instr::Abs { dst: d, src: s }),
                "sqrt" | "корен" => out.push(Instr::Sqrt { dst: d, src: s }),
                other => return Err(format!("RegVM: Неподдържана функция '{}'", other)),
            }
            Ok(d)
        }
    }
}

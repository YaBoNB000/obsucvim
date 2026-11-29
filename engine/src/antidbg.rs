
use crate::ast::*;
use crate::mangle::gen_name;
use crate::rng::Rng;
use crate::symtab::{Sym, SymTable};
use std::collections::{HashMap, HashSet};

const PRIMES: &[i64] = &[1009, 2003, 4001, 8191, 104729, 15485863, 20132659];

fn num(v: i64) -> Expr {
	Expr::Num {
		value: v as f64,
		isfloat: false,
	}
}

fn str_s(bytes: &[u8]) -> Expr {
	Expr::Str {
		bytes: bytes.to_vec(),
		is_binary: false,
	}
}

fn global(name: &str) -> Expr {
	Expr::Ident {
		name: name.to_string(),
		sym: None,
	}
}

fn global_call(table_name: &str, fn_name: &str, args: Vec<Expr>) -> Expr {
	let func = if fn_name.is_empty() {
		global(table_name)
	} else {
		Expr::Dot {
			obj: Box::new(global(table_name)),
			name: fn_name.to_string(),
		}
	};
	Expr::Call {
		func: Box::new(func),
		args,
	}
}

fn fresh(
	table: &mut SymTable,
	rng: &mut Rng,
	reserved: &mut HashSet<String>,
) -> (SymId, String) {
	let name = gen_name(rng, reserved);
	reserved.insert(name.clone());
	let id = table.syms.len() as SymId;
	table.syms.push(Sym {
		name: name.clone(),
		is_param: false,
		keep_name: false,
	});
	(id, name)
}

fn ident(s: SymId, table: &SymTable) -> Expr {
	Expr::Ident {
		name: table.name_of(s).to_string(),
		sym: Some(s),
	}
}

fn local1(name: String, sym: SymId, value: Expr) -> Stmt {
	Stmt::Local {
		names: vec![name],
		syms: vec![sym],
		values: vec![Some(value)],
	}
}

fn trap() -> Stmt {
	Stmt::While {
		cond: Box::new(Expr::Bool { value: true }),
		body: Block {
			stmts: Vec::new(),
		},
	}
}

/// Find the local that `body::apply_body` initialized as the dynamic
/// loader: `env[<charfn>(108, 111, 97, 100, 115, 116, 114, 105, 110,
/// 103)]` (the loader name spelled as ASCII codes). Returns its SymId
/// so `find_container` can recognize the locally-resolved call form.
fn loadstring_sym(stmts: &[Stmt]) -> Option<SymId> {
	const LS_CODES: [f64; 10] = [108.0, 111.0, 97.0, 100.0, 115.0, 116.0, 114.0, 105.0, 110.0, 103.0];
	for s in stmts {
		if let Stmt::Local { syms, values, .. } = s {
			for (sy, v) in syms.iter().zip(values.iter()) {
				if let Some(Expr::Index { idx, .. }) = v {
					if let Expr::Call { args, .. } = idx.as_ref() {
						if args.len() == LS_CODES.len()
							&& args
								.iter()
								.zip(LS_CODES.iter())
								.all(|(a, c)| matches!(a, Expr::Num { value, .. } if value == c))
						{
							return Some(*sy);
						}
					}
				}
			}
		}
	}
	None
}

fn find_container(stmts: &[Stmt]) -> Option<(Vec<Expr>, Expr)> {
	let bls_sym = loadstring_sym(stmts);
	match stmts.last() {
		Some(Stmt::ExprStmt(Expr::Call {
			func,
			args: inner_args,
			..
		})) if inner_args.is_empty() => match func.as_ref() {
			Expr::Call { func: ls, args: dec_args } if dec_args.len() == 1 => {
				let dec = &dec_args[0];
				if let Expr::Ident { name, sym } = ls.as_ref() {
					let is_loader = (name == "loadstring" && sym.is_none())
						|| (bls_sym.is_some() && *sym == bls_sym);
					if is_loader {
						if let Expr::Call { args: chunks, .. } = dec {
							return Some((chunks.clone(), dec.clone()));
						}
					}
				}
				None
			}
			_ => None,
		},
		_ => None,
	}
}

fn canary(
	table: &mut SymTable,
	rng: &mut Rng,
	reserved: &mut HashSet<String>,
) -> Vec<Stmt> {
	let (t_fn, t_fn_name) = fresh(table, rng, reserved);
	let (t_a, _) = fresh(table, rng, reserved);
	let (t_b, _) = fresh(table, rng, reserved);
	let a = rng.int(100, 999);
	let m = rng.int(7, 99);
	let c = rng.int(0, 999);
	let p = rng.int(97, 997);
	let expected = (a * m + c).rem_euclid(p);

	let body = Block {
		stmts: vec![
			local1(
				table.name_of(t_a).to_string(),
				t_a,
				num(a),
			),
			local1(
				table.name_of(t_b).to_string(),
				t_b,
				Expr::Bin {
					op: BinOp::Add,
					l: Box::new(Expr::Bin {
						op: BinOp::Mul,
						l: Box::new(ident(t_a, table)),
						r: Box::new(num(m)),
					}),
					r: Box::new(num(c)),
				},
			),
			Stmt::Return(vec![Expr::Bin {
				op: BinOp::Mod,
				l: Box::new(ident(t_b, table)),
				r: Box::new(num(p)),
			}]),
		],
	};
	vec![
		Stmt::Local {
			names: vec![t_fn_name],
			syms: vec![t_fn],
			values: vec![Some(Expr::Function {
				params: Vec::new(),
				param_syms: Vec::new(),
				vararg: false,
				body,
			})],
		},
		Stmt::If {
			cond: Box::new(Expr::Bin {
				op: BinOp::Ne,
				l: Box::new(Expr::Call {
					func: Box::new(ident(t_fn, table)),
					args: Vec::new(),
				}),
				r: Box::new(num(expected)),
			}),
			thenb: Block { stmts: vec![trap()] },
			elsifs: Vec::new(),
			elseb: None,
		},
	]
}

fn wrapper(
	cipher: &[u8],
	chunks_concat: Expr,
	dec_call: Expr,
	table: &mut SymTable,
	rng: &mut Rng,
	reserved: &mut HashSet<String>,
) -> Vec<Stmt> {
	let (t_t0, t_t0_name) = fresh(table, rng, reserved);
	// Plaintext-surface repair: the wrapper must not print readable host
	// references. All globals/libraries are resolved through the chunk
	// environment with numeric char-code names, anchored on the
	// documented ("")["char"] bootstrap.
	let (t_ac, t_ac_name) = fresh(table, rng, reserved);
	let (t_ae, t_ae_name) = fresh(table, rng, reserved);

	let (t_sum, t_sum_name) = fresh(table, rng, reserved);
	let (t_buf, t_buf_name) = fresh(table, rng, reserved);
	let (t_i, t_i_name) = fresh(table, rng, reserved);
	let prime = PRIMES[(rng.int(0, (PRIMES.len() - 1) as i64)) as usize];
	let mut expected: i64 = 0;
	for b in cipher {
		expected = expected.wrapping_add(*b as i64);
	}
	let expected = expected.rem_euclid(prime);

	let codes = |text: &str| -> Expr {
		Expr::Call {
			func: Box::new(Expr::Ident {
				name: t_ac_name.clone(),
				sym: Some(t_ac),
			}),
			args: text.bytes().map(|b| num(b as i64)).collect(),
		}
	};
	let env_get = |name: &str| -> Expr {
		Expr::Index {
			obj: Box::new(Expr::Ident {
				name: t_ae_name.clone(),
				sym: Some(t_ae),
			}),
			idx: Box::new(codes(name)),
		}
	};
	let lib_get = |lib: &str, member: &str| -> Expr {
		Expr::Index {
			obj: Box::new(env_get(lib)),
			idx: Box::new(codes(member)),
		}
	};
	let call = |func: Expr, args: Vec<Expr>| -> Expr {
		Expr::Call { func: Box::new(func), args }
	};

	let mut out: Vec<Stmt> = Vec::new();
	out.push(local1(
		t_ac_name.clone(),
		t_ac,
		Expr::Index {
			obj: Box::new(str_s(b"")),
			idx: Box::new(str_s(b"char")),
		},
	));
	out.push(local1(
		t_ae_name.clone(),
		t_ae,
		Expr::Bin {
			op: BinOp::Or,
			l: Box::new(Expr::Bin {
				op: BinOp::And,
				l: Box::new(global("getfenv")),
				r: Box::new(Expr::Call {
					func: Box::new(global("getfenv")),
					args: vec![num(1)],
				}),
			}),
			r: Box::new(global("_G")),
		},
	));
	out.push(local1(t_t0_name, t_t0, call(lib_get("os", "clock"), Vec::new())));
	out.push(local1(t_buf_name, t_buf, chunks_concat));
	out.push(local1(t_sum_name, t_sum, num(0)));
	out.push(Stmt::ForNum {
		var: t_i_name,
		var_sym: t_i,
		start: Box::new(num(1)),
		limit: Box::new(Expr::Un {
			op: UnOp::Len,
			e: Box::new(ident(t_buf, table)),
		}),
		step: None,
		body: Block {
			stmts: vec![Stmt::Assign {
				targets: vec![ident(t_sum, table)],
				values: vec![Expr::Bin {
					op: BinOp::Add,
					l: Box::new(ident(t_sum, table)),
					r: Box::new(call(
						lib_get("string", "byte"),
						vec![ident(t_buf, table), ident(t_i, table)],
					)),
				}],
			}],
		},
	});
	out.push(Stmt::If {
		cond: Box::new(Expr::Bin {
			op: BinOp::Ne,
			l: Box::new(Expr::Bin {
				op: BinOp::Mod,
				l: Box::new(ident(t_sum, table)),
				r: Box::new(num(prime)),
			}),
			r: Box::new(num(expected)),
		}),
		thenb: Block { stmts: vec![trap()] },
		elsifs: Vec::new(),
		elseb: None,
	});

	let (t_ok, t_ok_name) = fresh(table, rng, reserved);
	let (t_err, t_err_name) = fresh(table, rng, reserved);
	let (t_line, t_line_name) = fresh(table, rng, reserved);
	let offset = rng.int(1000, 99999);

	let run = Expr::Call {
		func: Box::new(Expr::Call {
			func: Box::new(env_get("loadstring")),
			args: vec![dec_call],
		}),
		args: Vec::new(),
	};
	out.push(Stmt::Local {
		names: vec![t_ok_name, t_err_name],
		syms: vec![t_ok, t_err],
		values: vec![Some(Expr::Call {
			func: Box::new(env_get("pcall")),
			args: vec![Expr::Function {
				params: Vec::new(),
				param_syms: Vec::new(),
				vararg: false,
				body: Block {
					stmts: vec![Stmt::Return(vec![run])],
				},
			}],
		})],
	});
	let err = || ident(t_err, table);
	let line = || ident(t_line, table);
	out.push(Stmt::If {
		cond: Box::new(Expr::Un {
			op: UnOp::Not,
			e: Box::new(ident(t_ok, table)),
		}),
		thenb: Block {
			stmts: vec![
				Stmt::If {
					cond: Box::new(Expr::Bin {
						op: BinOp::Eq,
						l: Box::new(call(env_get("type"), vec![err()])),
						r: Box::new(codes("string")),
					}),
					thenb: Block {
						stmts: vec![
							local1(
								t_line_name.clone(),
								t_line,
								call(
									lib_get("string", "match"),
									vec![err(), codes("[(:](%d+)")],
								),
							),
							Stmt::If {
								cond: Box::new(line()),
								thenb: Block {
									stmts: vec![Stmt::Assign {
										targets: vec![err()],
									values: vec![call(
										lib_get("string", "gsub"),
										vec![
											err(),
											codes("([(:])%d+"),
											Expr::Bin {
												op: BinOp::Concat,
												l: Box::new(codes("%1")),
												r: Box::new(Expr::Bin {
													op: BinOp::Add,
													l: Box::new(call(
														env_get("tonumber"),
														vec![line()],
													)),
													r: Box::new(num(offset)),
												}),
											},
											num(1),
										],
									)],
									}],
								},
								elsifs: Vec::new(),
								elseb: None,
							},
						],
					},
					elsifs: Vec::new(),
					elseb: None,
				},
				Stmt::ExprStmt(call(env_get("error"), vec![err(), num(0)])),
			],
		},
		elsifs: Vec::new(),
		elseb: None,
	});

	let threshold = rng.int(5, 15) + (cipher.len() / 10_000) as i64;
	out.push(Stmt::If {
		cond: Box::new(Expr::Bin {
			op: BinOp::Gt,
			l: Box::new(Expr::Bin {
				op: BinOp::Sub,
				l: Box::new(call(lib_get("os", "clock"), Vec::new())),
				r: Box::new(ident(t_t0, table)),
			}),
			r: Box::new(num(threshold)),
		}),
		thenb: Block { stmts: vec![trap()] },
		elsifs: Vec::new(),
		elseb: None,
	});

	out
}

pub fn apply_antidbg(
	block: &mut Block,
	table: &mut SymTable,
	rng: &mut Rng,
	reserved: &mut HashSet<String>,
) {
	let mut rsv = reserved.clone();
	rsv.extend(table.globals.iter().cloned());
	rsv.extend(table.syms.iter().map(|s| s.name.clone()));
	for g in [
		"loadstring", "pcall", "error", "type", "tonumber", "os", "string",
	] {
		rsv.insert(g.to_string());
	}

	let canary_stmts = canary(table, rng, &mut rsv);

	let mut new_stmts = Vec::new();
	new_stmts.extend(canary_stmts);

	let mut byte_map: HashMap<SymId, Vec<u8>> = HashMap::new();
	for s in &block.stmts {
		if let Stmt::Local { syms, values, .. } = s {
			for (sy, v) in syms.iter().zip(values.iter()) {
				if let Some(Expr::Str { bytes, .. }) = v {
					byte_map.insert(*sy, bytes.clone());
				}
			}
		}
	}
	match find_container(&block.stmts) {
		Some((chunks, dec_call)) => {
			let mut cipher = Vec::new();
			for c in &chunks {
				if let Expr::Ident { sym: Some(s), .. } = c {
					if let Some(b) = byte_map.get(s) {
						cipher.extend(b.iter());
					}
				}
			}
			let concat = chunks
				.iter()
				.fold(None, |acc: Option<Expr>, c: &Expr| match acc {
					None => Some(c.clone()),
					Some(a) => Some(Expr::Bin {
						op: BinOp::Concat,
						l: Box::new(a),
						r: Box::new(c.clone()),
					}),
				})
				.unwrap_or_else(|| {
					crate::limits::fatal("input exceeds compiler limit: antidbg container produced no ciphertext chunk")
				});
			let wrap = wrapper(&cipher, concat, dec_call, table, rng, &mut rsv);
			for s in block.stmts.iter().take(block.stmts.len() - 1) {
				new_stmts.push(s.clone());
			}
			new_stmts.extend(wrap);
		}
		None => {
			new_stmts.extend(block.stmts.iter().cloned());
		}
	}
	block.stmts = new_stmts;
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Joint body+antidbg regression: after `apply_body` switched the
	/// artifact tail from a bare global loader call to a locally
	/// resolved loader (`_bl(dec_call)()`), `find_container` must
	/// still locate the container so the antidbg wrapper is actually
	/// injected instead of silently skipped.
	#[test]
	fn body_container_is_found_and_wrapped_after_body_change() {
		let mut block = crate::parser::parse("print(\"hi\")\n", true).expect("test chunk parses");
		let mut table = crate::symtab::resolve(&mut block);
		let mut rng = Rng::new(42);
		let mut reserved: HashSet<String> = HashSet::new();
		crate::body::apply_body(&mut block, &mut table, &mut rng, &mut reserved, true);
		assert!(
			find_container(&block.stmts).is_some(),
			"antidbg must locate the body container (locally resolved loader)"
		);
		apply_antidbg(&mut block, &mut table, &mut rng, &mut reserved);
		let printed = crate::printer::print_chunk_luau(&table, &block);
		assert!(
			!printed.contains("loadstring"),
			"plaintext loader name leaked into wrapped output: {printed}"
		);
		assert!(crate::parser::parse(&printed, true).is_ok(), "wrapped output must parse");
	}
}

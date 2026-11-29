
use crate::ast::*;
use crate::mangle::{gen_name, reserved_set};
use crate::rng::Rng;
use crate::strings::{build_loader, encrypt, split_into_parts, KEY_LEN};
use crate::symtab::{Sym, SymTable};
use std::collections::HashSet;

fn fresh_sym(table: &mut SymTable, rng: &mut Rng, rsv: &mut HashSet<String>) -> (SymId, String) {
	let name = gen_name(rng, rsv);
	rsv.insert(name.clone());
	let id = table.syms.len() as SymId;
	table.syms.push(Sym {
		name: name.clone(),
		is_param: false,
		keep_name: false,
	});
	(id, name)
}

pub fn apply_body(
	block: &mut Block,
	table: &mut SymTable,
	rng: &mut Rng,
	reserved: &mut HashSet<String>,
	luau: bool,
) {
	let tim = crate::audit_gate::audit_enabled("OBSUCVIM_TIMING");
	let mut tmark = std::time::Instant::now();
	let mut tlog = |name: &str| {
		if tim {
			eprintln!("[time] body/{} = {:?}", name, tmark.elapsed());
			tmark = std::time::Instant::now();
		}
	};
	let text = if luau {
		crate::printer::print_chunk_luau(table, block)
	} else {
		crate::printer::print_chunk(table, block)
	};
	tlog("print_chunk");
	let compact = crate::minify::minify(&text, luau).unwrap_or(text);
	tlog("minify");

	let key: Vec<u8> = (0..KEY_LEN).map(|_| rng.int(0, 255) as u8).collect();
	let ct = encrypt(compact.as_bytes(), &key);
	tlog("encrypt");

	let n_chunks = (rng.int(3, 5) as usize).min(ct.len().max(1));
	let chunks = split_into_parts(&ct, n_chunks);

	let mut rsv = reserved_set(reserved);
	rsv.extend(table.globals.iter().cloned());
	rsv.extend(table.syms.iter().map(|s| s.name.clone()));
	// Reserve the loader's global name without spelling it (this file
	// must stay free of plaintext loader references; see below).
	rsv.insert(String::from_utf8(vec![108, 111, 97, 100, 115, 116, 114, 105, 110, 103]).expect("ascii"));
	let (loader, dec_sym, dec_name) = build_loader(table, rng, &mut rsv, &key, false);
	tlog("build_loader");

	let mut chunk_syms: Vec<SymId> = Vec::new();
	let mut chunk_stmts: Vec<Stmt> = Vec::new();
	for bytes in &chunks {
		let (id, name) = fresh_sym(table, rng, &mut rsv);
		chunk_syms.push(id);
		chunk_stmts.push(Stmt::Local {
			names: vec![name],
			syms: vec![id],
			values: vec![Some(Expr::Str {
				bytes: bytes.clone(),
				is_binary: true,
			})],
		});
	}

	// Resolve the dynamic loader into a local without a bare global
	// reference at the artifact tail:
	//   _bc = ("")["char"]
	//   _be = (getfenv and getfenv(1)) or _G
	//   _bl = _be[_bc(108, 111, 97, 100, 115, 116, 114, 105, 110, 103)]
	// apply_body runs after apply_strings, so no new sealable literal
	// may appear here; the string-metatable idiom matches the existing
	// antidbg canary anchor, and the loader name is built from byte
	// codes only. antidbg::find_container recognizes the _bl local by
	// this exact initializer shape.
	let (bc_sym, bc_name) = fresh_sym(table, rng, &mut rsv);
	let (be_sym, be_name) = fresh_sym(table, rng, &mut rsv);
	let (bl_sym, bl_name) = fresh_sym(table, rng, &mut rsv);
	let global = |name: &str| Expr::Ident {
		name: name.to_string(),
		sym: None,
	};
	let num = |v: i64| Expr::Num {
		value: v as f64,
		isfloat: false,
	};
	let loader_stmts = vec![
		Stmt::Local {
			names: vec![bc_name.clone()],
			syms: vec![bc_sym],
			values: vec![Some(Expr::Index {
				obj: Box::new(Expr::Str {
					bytes: Vec::new(),
					is_binary: false,
				}),
				idx: Box::new(Expr::Str {
					bytes: b"char".to_vec(),
					is_binary: false,
				}),
			})],
		},
		Stmt::Local {
			names: vec![be_name.clone()],
			syms: vec![be_sym],
			values: vec![Some(Expr::Bin {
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
			})],
		},
		Stmt::Local {
			names: vec![bl_name.clone()],
			syms: vec![bl_sym],
			values: vec![Some(Expr::Index {
				obj: Box::new(Expr::Ident {
					name: be_name,
					sym: Some(be_sym),
				}),
				idx: Box::new(Expr::Call {
					func: Box::new(Expr::Ident {
						name: bc_name,
						sym: Some(bc_sym),
					}),
					args: vec![108, 111, 97, 100, 115, 116, 114, 105, 110, 103]
						.into_iter()
						.map(num)
						.collect(),
				}),
			})],
		},
	];

	let dec_call = Expr::Call {
		func: Box::new(Expr::Ident {
			name: dec_name,
			sym: Some(dec_sym),
		}),
		args: chunk_syms
			.iter()
			.map(|s| Expr::Ident {
				name: table.name_of(*s).to_string(),
				sym: Some(*s),
			})
			.collect(),
	};
	let final_call = Expr::Call {
		func: Box::new(Expr::Call {
			func: Box::new(Expr::Ident {
				name: bl_name,
				sym: Some(bl_sym),
			}),
			args: vec![dec_call],
		}),
		args: Vec::new(),
	};

	let mut stmts = Vec::new();
	stmts.extend(loader);
	stmts.extend(loader_stmts);
	stmts.extend(chunk_stmts);
	stmts.push(Stmt::ExprStmt(final_call));
	block.stmts = stmts;
}

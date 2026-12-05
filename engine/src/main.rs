mod anti;
mod audit_gate;
mod guard;
mod limits;
mod ast;
mod junk;
mod lexer;
mod mangle;
mod minify;
mod parser;
mod printer;
mod rng;
mod symtab;
mod vmgen;

use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

struct Options {
	input: String,
	output: Option<String>,
	seed: Option<u64>,
	env_check: bool,
}

fn print_help() {
	print!(
		"obsucvim {} — Luau VM obfuscator
Usage: obsucvim [options] <input.lua> [output.lua]

Options:
  -o, --output <file>    output file (default: stdout)
  --seed <n>             PRNG seed (default: system entropy; use a fixed seed
                         for reproducible output)
  --env-check            开启纯 Luau 环境语义校验（默认开启）
  --no-env-check         关闭纯 Luau 环境语义校验
  -h, --help             show this help
  --version              show version
",
		VERSION
	);
}

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let mut opts = Options {
		input: String::new(),
		output: None,
		seed: None,
		env_check: true,
	};
	let mut i = 0;
	let mut positional: Vec<String> = Vec::new();
	while i < args.len() {
		match args[i].as_str() {
			"-h" | "--help" => {
				print_help();
				return ExitCode::SUCCESS;
			}
			"--version" => {
				println!("obsucvim {}", VERSION);
				return ExitCode::SUCCESS;
			}
			"-o" | "--output" => {
				i += 1;
				if i >= args.len() {
					eprintln!("error: --output requires a file");
					return ExitCode::FAILURE;
				}
				opts.output = Some(args[i].clone());
			}
			"--seed" => {
				i += 1;
				if i >= args.len() {
					eprintln!("error: --seed requires a number");
					return ExitCode::FAILURE;
				}
				match args[i].parse() {
					Ok(v) => opts.seed = Some(v),
					Err(_) => {
						eprintln!("error: --seed must be a number");
						return ExitCode::FAILURE;
					}
				}
			}
			"--env-check" => opts.env_check = true,
			"--no-env-check" => opts.env_check = false,
			s if s.starts_with('-') => {
				eprintln!("error: unknown option '{}'", s);
				print_help();
				return ExitCode::FAILURE;
			}
			_ => positional.push(args[i].clone()),
		}
		i += 1;
	}
	if positional.is_empty() {
		eprintln!("error: missing input file");
		print_help();
		return ExitCode::FAILURE;
	}
	opts.input = positional[0].clone();
	if positional.len() > 2 {
		eprintln!("error: unexpected extra argument '{}'", positional[2]);
		return ExitCode::FAILURE;
	}
	if positional.len() > 1 {
		opts.output = Some(positional[1].clone());
	}

	let luau = true;
	let seed = opts.seed;
	let src = match std::fs::read_to_string(&opts.input) {
		Ok(s) => s,
		Err(e) => {
			eprintln!("error: cannot read {}: {}", opts.input, e);
			return ExitCode::FAILURE;
		}
	};

	let result = (|| -> Result<String, String> {
		let mut block = parser::parse(&src, luau).map_err(|e| e.to_string())?;
		let table = symtab::resolve(&mut block);
		let mut rng = match seed {
			None => rng::Rng::from_entropy()?,
			Some(sv) => rng::Rng::new(sv),
		};

		// 核心底层管线：固定开启字符串密封、指令散列、超指令融合、环境守卫、原型布局洗牌、CCPD
		let mut seal_rng = rng.fork(0x5230_3632_5354_5253);
		vmgen::strseal::seal_literals(&mut block, &mut seal_rng);

		let vm_raw = audit_gate::audit_enabled("OBSUCVIM_VM_RAW");
		let program = vmgen::compile(
			&block,
			&table,
			&mut rng,
			false,
			true,
			true,
			true,
			true,
			true,
		);
		let caps = vmgen::caps::CapabilityManifest::from_program(
			&program,
			true,
			opts.env_check,
		);
		let n = program.fns.len();
		let carrier_bytes: Vec<Vec<u8>> = program
			.fns
			.iter()
			.map(|b| program.carrier.encode(b))
			.collect();
		let carrier_lengths: Vec<usize> = carrier_bytes.iter().map(Vec::len).collect();
		let tsrc = vmgen::template::generate(
			&program.opmap,
			&program.slot_perm,
			&program.slot_perms,
			(program.lane_base, program.lane_step),
			&program.carrier,
			&carrier_lengths,
			luau,
			&mut rng,
			n,
			true,
			program.has_loadstr,
			&program.nop_sites,
			&program.operand_sums,
			&program.operand_sums2,
			&program.chaff_folds,
			(
				program.chaff_mul,
				program.chaff_coeffs,
				program.chaff_pos,
				program.chaff_fn,
			),
			(program.ck_km, program.ck_kc),
			(program.mk1, program.mk2),
			(
				program.blob_km,
				program.blob_kc,
				program.blob_seed,
				program.blob_step,
			),
			&program.proto_layouts.iter().map(|l| l.as_tags()).collect::<Vec<_>>(),
			program.consts_mask_safe,
			&program.block_starts,
			&program.s_indices,
			true,
			&program.fv_sets,
			(program.fv_m1, program.fv_mc),
			opts.env_check,
			true,
			true,
			&caps,
			true,
			(program.um_init, program.um_mul, program.um_expected),
		);
		if audit_gate::audit_enabled("OBSUCVIM_VM_TSRC") {
			let path = audit_gate::audit_var("OBSUCVIM_VM_TSRC_PATH")
				.unwrap_or_else(|| "/tmp/vm_tsrc.lua".to_string());
			if let Err(e) = std::fs::write(&path, &tsrc) {
				eprintln!("[vm-tsrc] write {path} failed: {e}");
			}
		}

		let mut tblock = parser::parse(&tsrc, luau).map_err(|e| e.to_string())?;
		let mut ttable = symtab::resolve(&mut tblock);
		junk::inject(&mut tblock, &mut ttable, &mut rng, 2);
		mangle::mangle_v15_compact(&tblock, &mut ttable, &mut rng)
			.map_err(|e| format!("compact-name allocation: {e}"))?;

		let mut vm_name = String::from("VM");
		for st in tblock.stmts.iter() {
			if let ast::Stmt::Local { names, syms, .. } = st {
				if names.first().map(|s| s.as_str()) == Some("VM") {
					if let Some(id) = syms.first() {
						vm_name = ttable.syms[*id as usize].name.clone();
					}
				}
			}
		}

		let interp_src = printer::print_chunk_luau(&ttable, &tblock);
		let total_bytes: usize = carrier_bytes.iter().map(|c| c.len()).sum();
		let est_words = total_bytes / 4 + carrier_bytes.len() * vmgen::v15::CHUNKS + 4;
		let n_bw_slots = est_words / vmgen::v15::BW_SLOT_WORDS + 1;
		let mut slot_pool: Vec<i64> =
			(1..=std::cmp::max(126, n_bw_slots as i64 + 96)).collect();
		rng.shuffle(&mut slot_pool);
		let r1 = slot_pool[0];
		let r2 = slot_pool[1];
		let ks = slot_pool[2];
		let kg = slot_pool[3];
		let bw_slots: Vec<i64> = slot_pool[4..4 + n_bw_slots].to_vec();
		let sb_slot = slot_pool[4 + n_bw_slots];
		let sc_slot = slot_pool[5 + n_bw_slots];
		let kfrag: Vec<i64> = slot_pool[6 + n_bw_slots..11 + n_bw_slots].to_vec();
		let st_slots: Vec<i64> = slot_pool[11 + n_bw_slots..13 + n_bw_slots].to_vec();
		let cap_slots: [i64; 6] = [
			slot_pool[13 + n_bw_slots],
			slot_pool[14 + n_bw_slots],
			slot_pool[15 + n_bw_slots],
			slot_pool[16 + n_bw_slots],
			slot_pool[17 + n_bw_slots],
			slot_pool[18 + n_bw_slots],
		];
		let max_len = carrier_bytes.iter().map(|c| c.len()).max().unwrap_or(0);
		let mut avoid: Vec<i64> = vec![r1, r2, ks, kg, sb_slot, sc_slot];
		avoid.extend_from_slice(&bw_slots);
		avoid.extend_from_slice(&kfrag);
		avoid.extend_from_slice(&st_slots);
		avoid.extend_from_slice(&cap_slots);
		let (d1, d2) = vmgen::v15::decoy_slots(max_len, &avoid);
		let (scaffold_fields, fc) = vmgen::v15::scaffold(
			&mut rng,
			&interp_src,
			&vm_name,
			&carrier_bytes,
			r1,
			r2,
			ks,
			kg,
			d1,
			d2,
			&program.carrier,
			&bw_slots,
			(sb_slot, sc_slot),
			&cap_slots,
			&kfrag,
			&st_slots,
			&ttable.globals,
			true,
			program.um_init,
			program.um_mul,
			program.um_expected,
		);
		let mut exclude: Vec<i64> = vec![r1, r2, ks, kg, d1, d2, sb_slot, sc_slot];
		exclude.extend_from_slice(&bw_slots);
		exclude.extend_from_slice(&kfrag);
		exclude.extend_from_slice(&st_slots);
		exclude.extend_from_slice(&cap_slots);
		let mut fields = vmgen::v15::module_fields(
			&mut rng,
			&exclude,
			slot_pool.len() as i64,
			&cap_slots,
		);
		fields.extend(scaffold_fields);
		rng.shuffle(&mut fields);
		let module = ast::Expr::Table { fields };
		let root_name = "rt".to_string();
		let root_ref = || ast::Expr::Ident {
			name: root_name.clone(),
			sym: None,
		};
		let mut shell_block = ast::Block {
			stmts: vec![
				ast::Stmt::Local {
					names: vec![root_name.clone()],
					syms: vec![0],
					values: vec![Some(module)],
				},
				ast::Stmt::Return(vec![ast::Expr::Call {
					func: Box::new(ast::Expr::Method {
						obj: Box::new(root_ref()),
						name: fc,
						args: Vec::new(),
					}),
					args: vec![ast::Expr::Vararg],
				}]),
			],
		};
		let mut shell_table = symtab::resolve(&mut shell_block);
		mangle::mangle_v15_compact(&shell_block, &mut shell_table, &mut rng)
			.map_err(|e| format!("compact-name allocation: {e}"))?;

		if vm_raw {
			return Ok(printer::print_chunk_luau(&shell_table, &shell_block));
		}

		let out = printer::print_chunk_luau(&shell_table, &shell_block);
		let m = minify::minify(&out, luau).map_err(|e| format!("minify: {}", e))?;
		Ok(format!("\n{};", m.trim_end_matches('\n')))
	})();

	match result {
		Ok(out) => match &opts.output {
			Some(path) => match std::fs::write(path, out) {
				Ok(()) => {}
				Err(e) => {
					eprintln!("error: cannot write {}: {}", path, e);
					return ExitCode::FAILURE;
				}
			},
			None => print!("{}", out),
		},
		Err(e) => {
			eprintln!("error: {}", e);
			return ExitCode::FAILURE;
		}
	}
	ExitCode::SUCCESS
}

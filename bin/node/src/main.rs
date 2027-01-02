#![doc = include_str!("../README.md")]
#![doc(issue_tracker_base_url = "https://github.com/base/base/issues/")]
#![cfg_attr(docsrs, feature(doc_cfg, doc_auto_cfg))]
#![cfg_attr(not(test), warn(unused_crate_dependencies))]

use base_execution_cli::{Cli, StandardBaseRethNode, StandardNodeArgs};

type NodeCli = Cli<StandardNodeArgs>;

#[global_allocator]
static ALLOC: reth_cli_util::allocator::Allocator = reth_cli_util::allocator::new_allocator();

#[cfg(all(feature = "jemalloc-prof", unix))]
#[unsafe(export_name = "malloc_conf")]
static MALLOC_CONF: &[u8] = b"prof:true,prof_active:true,lg_prof_sample:19\0";

#[cfg(all(feature = "jemalloc", not(feature = "jemalloc-prof"), target_os = "linux"))]
#[unsafe(export_name = "malloc_conf")]
static MALLOC_CONF: &[u8] = b"narenas:4,tcache_max:4096,dirty_decay_ms:500,muzzy_decay_ms:0,background_thread:true,max_background_threads:1,thp:never,oversize_threshold:1048576\0";

fn main() {
    base_reth_cli::init_keccak_cache!();
    base_cli_utils::init_common!();
    base_reth_cli::init_reth!();
    base_reth_cli::init_snapshots!();
    base_reth_cli::init_engine!();
    base_reth_cli::init_rpc!();

    let cli = base_cli_utils::parse_cli!(NodeCli);

    cli.run(|builder, args| async move { StandardBaseRethNode::run(builder, args).await }).unwrap();
}

..
   # *******************************************************************************
   # Copyright (c) 2026 Contributors to the Eclipse Foundation
   #
   # See the NOTICE file(s) distributed with this work for additional
   # information regarding copyright ownership.
   #
   # This program and the accompanying materials are made available under the
   # terms of the Apache License Version 2.0 which is available at
   # https://www.apache.org/licenses/LICENSE-2.0
   #
   # SPDX-License-Identifier: Apache-2.0
   # *******************************************************************************

.. _kyron_runtime_architecture:

Kyron Runtime Component Architecture
====================================

.. document:: Kyron Runtime Component Architecture
   :id: doc__kyron_runtime_architecture
   :status: draft
   :version: 1
   :safety: QM
   :security: YES
   :realizes: wp__component_arch[version==1]

.. comp:: Kyron Runtime
   :id: comp__kyron_runtime
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :belongs_to: feat__orchestration[version==1]
   :implements: real_arc_int_op__kyron_runtime__rtb_new[version==1],real_arc_int_op__kyron_runtime__rtb_with_eng[version==1],real_arc_int_op__kyron_runtime__rtb_build[version==1],real_arc_int_op__kyron_runtime__eb_new[version==1],real_arc_int_op__kyron_runtime__eb_workers[version==1],real_arc_int_op__kyron_runtime__eb_queue_size[version==1],real_arc_int_op__kyron_runtime__eb_thr_prio[version==1],real_arc_int_op__kyron_runtime__eb_thr_aff[version==1],real_arc_int_op__kyron_runtime__eb_thr_sched[version==1],real_arc_int_op__kyron_runtime__eb_thr_stack[version==1],real_arc_int_op__kyron_runtime__eb_safety[version==1],real_arc_int_op__kyron_runtime__eb_safety_q[version==1],real_arc_int_op__kyron_runtime__eb_dedicated[version==1],real_arc_int_op__kyron_runtime__rt_block_on[version==1],real_arc_int_op__kyron_runtime__rt_block_eng[version==1],real_arc_int_op__kyron_runtime__rt_spawn[version==1],real_arc_int_op__kyron_runtime__rt_spawn_eng[version==1],real_arc_int_op__kyron_runtime__rt_shutdown[version==1],real_arc_int_op__kyron_runtime__spawn[version==1],real_arc_int_op__kyron_runtime__spawn_boxed[version==1],real_arc_int_op__kyron_runtime__spawn_reuse[version==1],real_arc_int_op__kyron_runtime__spawn_ded[version==1],real_arc_int_op__kyron_runtime__spawn_ded_box[version==1],real_arc_int_op__kyron_runtime__spawn_ded_reu[version==1],real_arc_int_op__kyron_runtime__jh_poll[version==1],real_arc_int_op__kyron_runtime__jh_abort[version==1],real_arc_int_op__kyron_runtime__yield_now[version==1]

Overview
--------

The Kyron runtime is a Rust ``async/await`` runtime. It is built from one or more
execution engines. Each engine has its own pool of async workers, which use a
work-stealing scheduler, and optional dedicated workers that keep a task on its thread.
The runtime also provides a safety worker, an I/O event loop, TCP/UDP networking,
timers and sleep, channels, ``select!``, iceoryx2-based IPC, and the
``#[kyron::main]`` attribute macro.

Static Architecture
-------------------

.. comp_arc_sta:: Kyron Runtime Static View
   :id: comp_arc_sta__kyron_runtime__static_view
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :belongs_to: comp__kyron_runtime[version==1]
   :fulfils: comp_req__kyron_runtime__async_task_exec[version==1],comp_req__kyron_runtime__fixed_worker_pool[version==1],comp_req__kyron_runtime__multi_engine[version==1],comp_req__kyron_runtime__dedicated_worker[version==1],comp_req__kyron_runtime__dedicated_locality[version==1],comp_req__kyron_runtime__dedicated_unknown_id[version==1],comp_req__kyron_runtime__worker_prio[version==1],comp_req__kyron_runtime__worker_affinity[version==1],comp_req__kyron_runtime__no_task_prio[version==1],comp_req__kyron_runtime__fifo_task_queue[version==1],comp_req__kyron_runtime__task_queue_size[version==1],comp_req__kyron_runtime__task_queue_overflow[version==1],comp_req__kyron_runtime__yield_now[version==1]

   .. needarch::
      :scale: 50
      :align: center

      {{ draw_component(need(), needs) }}

The runtime is structured into the following parts. Areas not yet covered by component
requirements are listed for orientation and are added together with their requirements.

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Part
     - Responsibility
   * - Runtime (``src/runtime``)
     - ``RuntimeBuilder`` and ``Runtime``: build a runtime from one or more execution engines,
       enter it with ``block_on`` and spawn tasks into a selected engine.
   * - Execution engine (``src/scheduler/execution_engine.rs``)
     - ``ExecutionEngineBuilder`` and ``ExecutionEngine``: own a fixed pool of async workers,
       the dedicated workers, and the optional safety worker of one engine.
   * - Scheduler (``src/scheduler/scheduler_mt.rs``, ``src/scheduler/task``)
     - Task representation, per-worker queues, work stealing between async workers, and
       routing of dedicated tasks to the queue of their dedicated worker.
   * - Workers (``src/scheduler/workers``)
     - Async workers, dedicated workers and the safety worker. Each one is an OS thread that
       polls the tasks assigned to it.
   * - I/O, networking, time, channels, IPC
     - Covered by later requirement areas.

Interfaces
----------

.. real_arc_int:: Kyron Runtime API
   :id: real_arc_int__kyron_runtime__runtime_api
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :language: rust
   :fulfils: comp_req__kyron_runtime__async_task_exec[version==1],comp_req__kyron_runtime__fixed_worker_pool[version==1],comp_req__kyron_runtime__multi_engine[version==1],comp_req__kyron_runtime__dedicated_worker[version==1],comp_req__kyron_runtime__dedicated_locality[version==1],comp_req__kyron_runtime__dedicated_unknown_id[version==1],comp_req__kyron_runtime__worker_prio[version==1],comp_req__kyron_runtime__worker_affinity[version==1],comp_req__kyron_runtime__no_task_prio[version==1],comp_req__kyron_runtime__fifo_task_queue[version==1],comp_req__kyron_runtime__task_queue_size[version==1],comp_req__kyron_runtime__task_queue_overflow[version==1],comp_req__kyron_runtime__yield_now[version==1]

   The public Rust API of the runtime for building engines and runtimes, entering the runtime
   and spawning tasks.

.. real_arc_int_op:: kyron::runtime::RuntimeBuilder::new
   :id: real_arc_int_op__kyron_runtime__rtb_new
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Create a runtime builder without engines. Defined in ``src/kyron/src/runtime/runtime_impl.rs`` as ``RuntimeBuilder::new``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::RuntimeBuilder::with_engine
   :id: real_arc_int_op__kyron_runtime__rtb_with_eng
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Add an execution engine to the runtime. Defined in ``src/kyron/src/runtime/runtime_impl.rs`` as ``RuntimeBuilder::with_engine``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::RuntimeBuilder::build
   :id: real_arc_int_op__kyron_runtime__rtb_build
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Build the runtime from its execution engines. Defined in ``src/kyron/src/runtime/runtime_impl.rs`` as ``RuntimeBuilder::build``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::new
   :id: real_arc_int_op__kyron_runtime__eb_new
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Create an execution engine configuration. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::new``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::workers
   :id: real_arc_int_op__kyron_runtime__eb_workers
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Set the number of async workers. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::workers``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::task_queue_size
   :id: real_arc_int_op__kyron_runtime__eb_queue_size
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Set the size of the task queue of each async worker. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::task_queue_size``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::thread_priority
   :id: real_arc_int_op__kyron_runtime__eb_thr_prio
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Set the OS priority of the async workers. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::thread_priority``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::thread_affinity
   :id: real_arc_int_op__kyron_runtime__eb_thr_aff
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Set the CPU affinity of the async workers. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::thread_affinity``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::thread_scheduler
   :id: real_arc_int_op__kyron_runtime__eb_thr_sched
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Set the OS scheduler type of the async workers. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::thread_scheduler``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::thread_stack_size
   :id: real_arc_int_op__kyron_runtime__eb_thr_stack
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Set the stack size of the async workers. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::thread_stack_size``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::enable_safety_worker
   :id: real_arc_int_op__kyron_runtime__eb_safety
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Enable the safety worker of the engine. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::enable_safety_worker``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::safety_worker_task_queue_size
   :id: real_arc_int_op__kyron_runtime__eb_safety_q
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Set the task queue size of the safety worker. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::safety_worker_task_queue_size``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::ExecutionEngineBuilder::with_dedicated_worker
   :id: real_arc_int_op__kyron_runtime__eb_dedicated
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Add a dedicated worker to the engine. Defined in ``src/kyron/src/scheduler/execution_engine.rs`` as ``ExecutionEngineBuilder::with_dedicated_worker``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::Runtime::block_on
   :id: real_arc_int_op__kyron_runtime__rt_block_on
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Run a future to completion on the default engine, blocking the current thread. Defined in ``src/kyron/src/runtime/runtime_impl.rs`` as ``Runtime::block_on``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::Runtime::block_on_engine
   :id: real_arc_int_op__kyron_runtime__rt_block_eng
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Run a future to completion on a specified engine, blocking the current thread. Defined in ``src/kyron/src/runtime/runtime_impl.rs`` as ``Runtime::block_on_engine``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::Runtime::spawn
   :id: real_arc_int_op__kyron_runtime__rt_spawn
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Start a future asynchronously on the default engine. Defined in ``src/kyron/src/runtime/runtime_impl.rs`` as ``Runtime::spawn``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::Runtime::spawn_in_engine
   :id: real_arc_int_op__kyron_runtime__rt_spawn_eng
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Start a future asynchronously on a specified engine. Defined in ``src/kyron/src/runtime/runtime_impl.rs`` as ``Runtime::spawn_in_engine``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::runtime::Runtime::shutdown
   :id: real_arc_int_op__kyron_runtime__rt_shutdown
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Stop all engines and their worker threads. Defined in ``src/kyron/src/runtime/runtime_impl.rs`` as ``Runtime::shutdown``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::spawn
   :id: real_arc_int_op__kyron_runtime__spawn
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Spawn a task on the async workers. Defined in ``src/kyron/src/lib.rs`` as ``spawn``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::spawn_from_boxed
   :id: real_arc_int_op__kyron_runtime__spawn_boxed
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Spawn an already boxed task on the async workers. Defined in ``src/kyron/src/lib.rs`` as ``spawn_from_boxed``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::spawn_from_reusable
   :id: real_arc_int_op__kyron_runtime__spawn_reuse
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Spawn a reusable task on the async workers. Defined in ``src/kyron/src/lib.rs`` as ``spawn_from_reusable``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::spawn_on_dedicated
   :id: real_arc_int_op__kyron_runtime__spawn_ded
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Spawn a task on a dedicated worker. Defined in ``src/kyron/src/lib.rs`` as ``spawn_on_dedicated``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::spawn_from_boxed_on_dedicated
   :id: real_arc_int_op__kyron_runtime__spawn_ded_box
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Spawn an already boxed task on a dedicated worker. Defined in ``src/kyron/src/lib.rs`` as ``spawn_from_boxed_on_dedicated``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::spawn_from_reusable_on_dedicated
   :id: real_arc_int_op__kyron_runtime__spawn_ded_reu
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Spawn a reusable task on a dedicated worker. Defined in ``src/kyron/src/lib.rs`` as ``spawn_from_reusable_on_dedicated``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::JoinHandle (Future)
   :id: real_arc_int_op__kyron_runtime__jh_poll
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Await the completion and the result of a spawned task. Defined in ``src/kyron/src/scheduler/join_handle.rs`` as ``Future for JoinHandle::poll``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::JoinHandle::abort
   :id: real_arc_int_op__kyron_runtime__jh_abort
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Abort a spawned task cooperatively. Defined in ``src/kyron/src/scheduler/join_handle.rs`` as ``JoinHandle::abort``; the contract is documented in its rustdoc.

.. real_arc_int_op:: kyron::futures::yield_now::yield_now
   :id: real_arc_int_op__kyron_runtime__yield_now
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :included_by: real_arc_int__kyron_runtime__runtime_api[version==1]

   Give control back to the worker so that other queued tasks run first. Defined in
   ``src/kyron/src/futures/yield_now.rs`` as ``yield_now``; the contract is documented in its
   rustdoc.

Interface Operations Without Code Link
--------------------------------------

Every interface operation is linked to its implementation by a ``req-Id`` tag in the code. The
table lists the operations whose tag is missing; it is empty when the architecture and the
code are consistent.

.. needtable::
   :types: real_arc_int_op
   :filter: "kyron_runtime" in id and not source_code_link
   :columns: id;title
   :style: table

Requirements Linked to Component Architecture
---------------------------------------------

.. needtable::
   :types: comp_req
   :filter: "comp__kyron_runtime" in satisfied_by
   :columns: id;title;fulfils_back
   :style: table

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

   The generated diagram above shows the interface operations of the executor core. The
   diagram below shows the parts of the component, one box per row of the table below, and
   their main dependencies. Dashed arrows are wake-ups through a task's waker.

   .. uml::

      @startuml
      component "kyron-macros\n~#[kyron::main]" as mac
      package "Kyron Runtime" {
         [Runtime] as rt
         [Execution engine] as eng
         [Scheduler] as sch
         [Workers\n(async, dedicated, safety)] as wrk
         [Safety API] as saf
         [I/O driver\n(io, mio)] as io
         [Networking] as net
         [IPC (iceoryx2)] as ipc
         [Time\n(timer wheel, sleep)] as tim
         [Channels and select!] as ch
         [Futures and\ncommon types] as fut
      }
      [Kyron Foundation] as fnd
      [OS poller\n(poll(2))] as os

      mac --> rt : build runtime,\nrun annotated function
      rt --> eng : one or more engines,\nblock_on, spawn
      rt --> fut : spawn_from_reusable
      eng --> wrk : start async, dedicated\nand safety worker
      eng --> sch : create queues
      saf --> sch : spawn safety task
      wrk --> sch : pop, steal, requeue;\nunpark siblings
      wrk --> io : park in poller;\npoll every 32 tasks
      wrk --> tim : process expired timers
      net --> io : register socket
      ipc --> io : register event fd
      io --> os
      io ..> sch : wake I/O task
      tim ..> sch : wake sleeping task
      ch ..> sch : wake receiver
      sch --> fnd : task queues
      eng --> fnd : ThreadWaitBarrier
      @enduml

The runtime is structured into the following parts. Only the executor core is covered by
component requirements so far, so only the executor core parts are linked to requirements. The
other parts get their links when their requirements are added.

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
   * - I/O driver (``src/io``, ``src/mio``)
     - Registers OS file descriptors (sockets, iceoryx2 event fds) with the OS poller (POSIX
       ``poll(2)`` on Linux and QNX) and wakes the tasks waiting for their readiness. A parked
       async worker waits in the poller, and busy async workers check it without waiting every
       32 tasks, see :need:`comp_arc_dyn__kyron_runtime__io_wait_wake`. ``kyron::mio`` also
       exposes the non-blocking OS sockets that ``kyron::net`` is built on.
   * - Networking (``src/net``)
     - ``TcpListener``, ``TcpStream`` and ``UdpSocket``: non-blocking sockets on top of the I/O
       driver.
   * - IPC (``src/ipc/iceoryx2``)
     - Async iceoryx2 event ``Listener``. Its file descriptor is registered with the I/O driver.
   * - Time (``src/time``, ``src/futures/sleep.rs``)
     - ``Clock``, ``Instant``, ``sleep`` and the timer wheel. Expired timers are processed when a
       worker wakes up from parking and by busy workers every 32 tasks. A parked worker usually
       uses the next timer expiry as its wait timeout.
   * - Channels and ``select!`` (``src/channels``, ``src/macros``)
     - Single-producer single-consumer and broadcast channels, and the ``select!`` macro.
   * - Safety API and safety worker (``src/safety.rs``, ``src/scheduler/workers/safety_worker.rs``)
     - ``kyron::safety::spawn*``: tasks whose error result can be handled by the safety worker.
       The conditions are shown in :need:`comp_arc_dyn__kyron_runtime__safety_worker`.
   * - Futures and common types (``src/futures``, ``src/common``)
     - ``ReusableBoxFuture`` and its pool (taken by ``spawn_from_reusable``), ``yield_now``,
       ``sleep``, and shared types such as ``UniqueWorkerId``.
   * - Attribute macro (crate ``kyron-macros``)
     - ``#[kyron::main]``: builds a runtime from its arguments and runs the annotated function in
       it.

All parts use the queues, synchronisation and threading primitives of
:need:`comp__kyron_foundation`.

Dynamic Architecture
--------------------

The three sequences below show how a task runs, how a task waits for I/O, and how the safety
worker takes over the error handling of a safety task.

.. comp_arc_dyn:: Task Life Cycle
   :id: comp_arc_dyn__kyron_runtime__task_lifecycle
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :belongs_to: comp__kyron_runtime[version==1]
   :fulfils: comp_req__kyron_runtime__async_task_exec[version==1],comp_req__kyron_runtime__fifo_task_queue[version==1],comp_req__kyron_runtime__task_queue_overflow[version==1]

   A task spawned on async worker A is stolen and run by async worker B.

   .. uml::

      @startuml
      participant "Application task\n(on async worker A)" as app
      participant "kyron::spawn" as api
      participant "Async scheduler" as sched
      participant "Local queue of A\n(kyron-foundation)" as qa
      participant "Global queue\n(kyron-foundation)" as gq
      participant "Async worker B" as wb
      participant "JoinHandle" as jh

      == A spawns the task ==
      app -> api: spawn(future)
      api -> sched: create task and JoinHandle
      sched -> qa: push(task)
      alt local queue full
         qa -> gq: move part of the local queue
         alt still no room (global queue full)
            sched -> sched: panic (overflow)
         end
      end
      opt no worker is searching for work
         sched -> wb: unpark a parked worker
      end
      api --> app: JoinHandle
      app -> jh: .await
      jh --> app: Poll::Pending (waker stored)

      == B looks for work ==
      opt every 16th task
         wb -> gq: fetch_from: move a batch\ninto the queue of B
      end
      wb -> wb: pop own queue (oldest first)
      opt own queue empty
         opt fewer than half of the workers are searching
            wb -> qa: steal_into(queue of B)\n(every other worker, random start)
            qa --> wb: at most half of the tasks of A
            opt nothing stolen
               wb -> gq: fetch_from: move a batch\ninto the queue of B
            end
         end
         opt still no task
            wb -> wb: park (see I/O Wait and Wake)
         end
      end

      == B runs the task ==
      wb -> wb: poll(task)
      alt Poll::Pending
         note over wb: the task waits until its waker\nputs it back into a queue
      else Poll::Ready(result)
         wb -> jh: store result
         jh -> sched: wake the awaiting task:\nback into a queue
         sched -> app: an async worker polls A's task again
         app -> jh: poll
         jh --> app: Poll::Ready(result)
      end
      @enduml

   Every async worker takes the tasks of its own queue in FIFO order. Every 16th task it moves a
   batch of tasks from the global queue into its own queue. A worker with an empty queue steals
   only while fewer than half of the async workers are searching; otherwise it parks. The limit
   on searching workers is rounded up and not strictly enforced: concurrent workers can exceed
   it briefly.

.. comp_arc_dyn:: I/O Wait and Wake
   :id: comp_arc_dyn__kyron_runtime__io_wait_wake
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :belongs_to: comp__kyron_runtime[version==1]

   A task reads from a socket that has no data yet. The same sequence applies to ``UdpSocket``
   and to the iceoryx2 event ``Listener``.

   .. uml::

      @startuml
      participant "Application task" as app
      participant "TcpStream" as net
      participant "I/O registration" as reg
      participant "Async scheduler" as sched
      participant "Parked async worker\n(holds the I/O driver)" as drv
      participant "Timer wheel" as tw
      participant "OS poller" as os
      participant "Busy async worker" as busy

      == The task waits ==
      app -> net: read(buf).await
      net -> os: non-blocking read
      os --> net: WouldBlock
      net -> reg: store the task's waker\nfor READABLE
      net --> app: Poll::Pending

      == A worker without work parks ==
      note over drv: the first parking worker takes the I/O driver;\nthe others wait on a condition variable
      drv -> tw: next timer expiry
      tw --> drv: expiry, or none
      drv -> os: poll(timeout until expiry)\nno timeout if none, or if another\nparked worker already waits for it
      alt socket readable
         os --> drv: READABLE event
         drv -> reg: wake(readiness)
         reg -> sched: waker.wake(): task back into a queue
      else a task is spawned meanwhile
         sched -> os: unpark: wake the internal\nwaker of the I/O driver
         os --> drv: internal waker event
      else timer expired
         os --> drv: timeout
      end
      drv -> tw: process expired timers

      == Alternatively, a busy worker sees the event ==
      busy -> tw: process expired timers (every 32 tasks)
      busy -> os: poll(timeout 0), if the I/O driver is free\n(every 32 tasks)
      os --> busy: READABLE event
      busy -> reg: wake(readiness)
      reg -> sched: waker.wake(): task back into a queue

      == The task runs again ==
      sched -> app: an async worker polls the task again
      app -> net: read(buf)
      net -> os: non-blocking read
      os --> net: n bytes
      net --> app: Poll::Ready(n bytes)
      @enduml

   The wait timeout is the next timer expiry, or none when another parked worker already waits
   for that expiry. Busy async workers also call the poller with a zero timeout every 32 tasks,
   so readiness is seen without a parked worker. A task spawned while a worker waits in the OS
   poller wakes that worker through the internal waker of the I/O driver.

.. comp_arc_dyn:: Safety Worker Error Handling
   :id: comp_arc_dyn__kyron_runtime__safety_worker
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :belongs_to: comp__kyron_runtime[version==1]

   A parent task spawns a safety task, and the safety task fails. Calling the safety API from a
   dedicated worker is a non-recoverable error. Without a safety worker
   (``enable_safety_worker`` not called) the safety API falls back to the regular path and
   raises no error; an application that needs the safety worker calls
   ``kyron::safety::ensure_safety_enabled()`` first. The current release is QM, so an integrator
   must not rely on this sequence for a safety goal (see :ref:`kyron_safety_plan`).

   .. uml::

      @startuml
      participant "Parent task\n(async worker)" as parent
      participant "kyron::safety" as api
      participant "Async scheduler" as sched
      participant "Async worker" as aw
      participant "Safety task" as child
      participant "Safety queue\n(kyron-foundation TriggerQueue)" as sq
      participant "Safety worker" as sw

      opt the application needs the safety worker
         parent -> api: ensure_safety_enabled()
         note right of api: non-recoverable error\nwithout a safety worker
      end
      parent -> api: spawn(future returning SafetyResult)
      alt called on a dedicated worker
         api -> api: non-recoverable error
      end
      api -> sched: create safety task, push into a queue
      api --> parent: JoinHandle
      parent -> parent: JoinHandle.await: store waker,\nPoll::Pending
      aw -> child: poll
      child --> aw: Poll::Ready(result)
      alt Err, safety worker enabled, parent waiting and not running
         aw -> sq: push(parent task) through the safety waker
         alt safety queue full
            aw -> aw: non-recoverable error
         end
         sw -> sq: pop (waits up to 100 ms per try)
         sq --> sw: parent task
         sw -> parent: poll: parent handles the error\non the safety worker thread
      else Ok, or any condition above not met\n(for example no safety worker: regular path)
         aw -> sched: wake parent: back into a queue
         sched -> parent: parent continues on an async worker
      end
      @enduml

   A non-recoverable error logs the error and panics (``not_recoverable_error!``).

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

Further Interfaces
------------------

The following public interfaces have no component requirements yet. They are described at the
interface level only. Their operations and code links are added together with their
requirements. The contract of each type and function is documented in its rustdoc.

.. real_arc_int:: Kyron Networking API
   :id: real_arc_int__kyron_runtime__net_api
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   ``kyron::net``: ``TcpListener``, ``TcpStream`` and ``UdpSocket``. They expose the
   application to network input. Kyron provides no authentication or encryption (see
   :ref:`kyron_security_plan`).

.. real_arc_int:: Kyron OS I/O Layer API
   :id: real_arc_int__kyron_runtime__mio_api
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   ``kyron::mio``: the non-blocking OS sockets (``TcpListenerBridge``, ``TcpStreamBridge``,
   ``UdpSocketBridge``), ``Poll``, ``Registry`` and raw file descriptor support that the I/O
   driver and ``kyron::net`` are built on. Like ``kyron::net``, it exposes the application to
   network input.

.. real_arc_int:: Kyron Futures and Common Types
   :id: real_arc_int__kyron_runtime__futures_api
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   ``kyron::futures::reusable_box_future`` (``ReusableBoxFuture`` and its pool, taken by
   ``spawn_from_reusable``) and ``kyron::common::types`` (``UniqueWorkerId``, ``TaskId``,
   ``FutureBox``).

.. real_arc_int:: Kyron I/O API
   :id: real_arc_int__kyron_runtime__io_api
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   ``kyron::io``: the async read and write traits, ``ReadBuf``, ``ReadinessState`` and
   ``BridgedFd``, which makes any pollable file descriptor usable from a task.

.. real_arc_int:: Kyron IPC API
   :id: real_arc_int__kyron_runtime__ipc_api
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   ``kyron::ipc::iceoryx2``: the async iceoryx2 event listener (``AsyncListener``, with
   ``wait_one`` and ``wait_all``) and the ``EventBuilderAsyncExt`` trait that creates it. The
   module also re-exports the ``iceoryx2`` and ``iceoryx2_cal`` crates, so their whole API is
   reachable through it. It is built only with the ``iceoryx2-ipc`` feature (on by default; the
   Bazel flag ``//src/flags:enable_ipc``).

.. real_arc_int:: Kyron Time API
   :id: real_arc_int__kyron_runtime__time_api
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   ``kyron::time::clock`` (``Clock``, ``Instant``) and ``kyron::futures::sleep`` (``sleep``).

.. real_arc_int:: Kyron Channels API
   :id: real_arc_int__kyron_runtime__channels_api
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   ``kyron::channels``: the ``spsc`` and ``spmc_broadcast`` channels, and the ``kyron::select!``
   macro.

.. real_arc_int:: Kyron Safety API
   :id: real_arc_int__kyron_runtime__safety_api
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   ``kyron::safety``: ``spawn``, ``spawn_from_boxed``, ``spawn_from_reusable`` and their
   ``_on_dedicated`` variants, for futures that return ``SafetyResult``. The safety worker
   itself is enabled by ``ExecutionEngineBuilder::enable_safety_worker`` of
   :need:`real_arc_int__kyron_runtime__runtime_api`.

.. real_arc_int:: Kyron Main Macro
   :id: real_arc_int__kyron_runtime__main_macro
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   ``#[kyron::main]``: an attribute macro that builds a runtime from its arguments and runs the
   annotated async function in it.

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

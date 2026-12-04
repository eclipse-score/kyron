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

.. _kyron_runtime_requirements:

Kyron Runtime Component Requirements
====================================

.. document:: Kyron Runtime Component Requirements
   :id: doc__kyron_runtime_requirements
   :status: draft
   :version: 1
   :safety: QM
   :security: YES
   :realizes: wp__requirements_comp[version==1]

The component requirements (``comp_req``) of this component are derived from the orchestration
executor feature requirements of the S-CORE platform. They are added area by area. Each one
carries ``safety: QM`` and is satisfied by :need:`comp__kyron_runtime`.

Some areas have no fitting platform feature requirement yet. Their requirements are listed
under :ref:`kyron_runtime_reqs_without_parent` without a ``derived_from`` link, until the
platform adds parents
(`eclipse-score/score#2029 <https://github.com/eclipse-score/score/issues/2029>`_). This is a
recorded deviation of the module safety plan.

Component Requirements
----------------------

Executor Core
~~~~~~~~~~~~~

.. comp_req:: Cooperative Async Task Execution
   :id: comp_req__kyron_runtime__async_task_exec
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_async_rt[version==1]

   The runtime shall execute tasks provided as Rust futures (``async``/``await``) on its async
   worker threads, polling each task cooperatively until it completes.

.. comp_req:: Fixed Async Worker Pool
   :id: comp_req__kyron_runtime__fixed_worker_pool
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_fixed_pool[version==1]

   An execution engine shall run its async tasks on a fixed number of async worker threads. The
   number is configured when the engine is built, in the range 1 to 128, and does not change
   while the engine runs. A configuration outside this range shall be rejected when the engine
   is built.

.. comp_req:: Multiple Isolated Execution Engines
   :id: comp_req__kyron_runtime__multi_engine
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_pool_isolation[version==1], feat_req__orchestration__exec_scale_instances[version==1]

   The runtime shall support multiple execution engines, each with its own async worker threads.
   A task shall run only on the worker threads of the execution engine it was spawned into.

Blocking Work
~~~~~~~~~~~~~

.. comp_req:: Dedicated Workers
   :id: comp_req__kyron_runtime__dedicated_worker
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_block_threads[version==1]

   An execution engine shall support dedicated workers. Each dedicated worker runs on its own OS
   thread outside the async worker pool and is identified by a unique worker ID. A blocking call
   on a dedicated worker shall not block the async workers, and a blocking call on an async
   worker shall not block the dedicated workers. Registering the same worker ID twice shall be
   rejected when the engine is built.

.. comp_req:: Dedicated Worker Task Locality
   :id: comp_req__kyron_runtime__dedicated_locality
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_block_threads[version==1]

   A task spawned on a dedicated worker shall run only on the thread of that dedicated worker,
   including after it yields.

.. comp_req:: Spawn on Unregistered Dedicated Worker
   :id: comp_req__kyron_runtime__dedicated_unknown_id
   :reqtype: Interface
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_block_threads[version==1]

   Spawning a task on a dedicated worker ID that is not registered in the execution engine shall
   be reported as a non-recoverable error.

Worker Threads
~~~~~~~~~~~~~~

.. comp_req:: Uniform Async Worker Priority
   :id: comp_req__kyron_runtime__worker_prio
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_os_prio[version==1]

   All async workers of an execution engine shall run with the same OS thread priority and
   scheduler type, configured once per execution engine. If only one of the two is configured,
   both shall be inherited from the thread that starts the execution engine.

.. comp_req:: Async Worker Affinity
   :id: comp_req__kyron_runtime__worker_affinity
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_thread_aff[version==1]

   The CPU core affinity of the async workers shall be configurable per execution engine. A
   CPU core outside the range supported by the system shall be reported as a non-recoverable
   error.

Task Scheduling
~~~~~~~~~~~~~~~

.. comp_req:: No Task Priorities
   :id: comp_req__kyron_runtime__no_task_prio
   :reqtype: Interface
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_no_int_prios[version==1]

   The operations that spawn a task on the async workers shall not take a task priority, and
   the scheduler shall not order the tasks of an execution engine by priority.

.. comp_req:: FIFO Task Queues
   :id: comp_req__kyron_runtime__fifo_task_queue
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_fifo_fair_sched[version==1]

   Each async worker shall take the tasks of its local task queue in FIFO order. It shall also
   take tasks from the global queue of its execution engine at regular intervals, so that a
   busy local queue does not starve the tasks in the global queue.

.. comp_req:: Task Queue Size
   :id: comp_req__kyron_runtime__task_queue_size
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_fifo_fair_sched[version==1]

   The size of the local task queue of the async workers shall be configurable per execution
   engine. A size that is smaller than 2 or not a power of two shall be rejected as a non-recoverable
   error when the execution engine is configured.

.. comp_req:: Task Queue Overflow
   :id: comp_req__kyron_runtime__task_queue_overflow
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_fifo_fair_sched[version==1]

   When the local task queue of an async worker is full, tasks shall move to the global queue
   of the execution engine. When the global queue is also full, spawning a task shall be
   reported as a non-recoverable error.

Cooperative Yielding
~~~~~~~~~~~~~~~~~~~~

.. comp_req:: Yield Operation
   :id: comp_req__kyron_runtime__yield_now
   :reqtype: Interface
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_yielding[version==1]

   The runtime shall provide an operation with which a task gives control back to its worker,
   so that other queued tasks can run before the task continues.

.. comp_req:: Yielding Guideline
   :id: comp_req__kyron_runtime__yield_guideline
   :reqtype: Non-Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_yielding[version==1]

   The user manual shall describe how to divide long-running operations into cooperatively
   yielding segments, and when to use a dedicated worker instead.

Timers and Channels
~~~~~~~~~~~~~~~~~~~

.. comp_req:: Async Sleep
   :id: comp_req__kyron_runtime__sleep
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_async_rt[version==1]

   The runtime shall provide an asynchronous sleep that completes no earlier than the requested
   duration and does not block its worker thread, so that other tasks run while a task sleeps.

.. comp_req:: Single-Producer Single-Consumer Channel
   :id: comp_req__kyron_runtime__spsc_channel
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_async_rt[version==1]

   The runtime shall provide a bounded single-producer single-consumer channel that delivers
   values in the order they were sent. Sending into a full channel shall fail without blocking.
   After the receiver is dropped, sending shall fail. After the sender is dropped, receiving
   shall report the closed channel once all values sent before are received.

.. comp_req:: Broadcast Channel
   :id: comp_req__kyron_runtime__broadcast_channel
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_async_rt[version==1]

   The runtime shall provide a bounded single-producer broadcast channel that delivers every
   value to every receiver. The maximum number of receivers is set when the channel is created:
   adding a receiver beyond it shall fail, and a maximum of zero shall be rejected. Sending
   shall report an overflow for a receiver whose buffer is full, without blocking the sender or
   the other receivers.

Dedicated Worker Threads
~~~~~~~~~~~~~~~~~~~~~~~~

.. comp_req:: Dedicated Worker Affinity
   :id: comp_req__kyron_runtime__dedicated_affinity
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]
   :derived_from: feat_req__orchestration__exec_thread_aff[version==1]

   The CPU affinity of each dedicated worker shall be configurable. An affinity that names a CPU
   core outside the supported range shall be rejected with an error.

.. _kyron_runtime_reqs_without_parent:

Requirements Without a Platform Parent
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The platform has no feature requirement yet that these requirements can be derived from
(`eclipse-score/score#2029 <https://github.com/eclipse-score/score/issues/2029>`_). They have no
``derived_from`` link until it does. The safety worker requirements are QM like the rest of
Kyron: no safety goal may rely on them (see :ref:`kyron_safety_plan`).

.. comp_req:: Worker Thread Parameters
   :id: comp_req__kyron_runtime__thread_params
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]

   The thread stack size of the async workers, and the thread priority, scheduler and stack size
   of each dedicated worker, shall be configurable. A stack size below the minimum of the
   operating system shall be rejected with an error.

.. comp_req:: Spawn From Reusable Futures
   :id: comp_req__kyron_runtime__reusable_spawn
   :reqtype: Interface
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]

   The runtime shall spawn tasks from a pool of reusable futures, on the async workers and on a
   dedicated worker. Taking a future from an exhausted pool shall fail with an error, and a
   future shall be available again after its task completes.

.. comp_req:: TCP Networking
   :id: comp_req__kyron_runtime__tcp
   :reqtype: Interface
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]

   The runtime shall provide asynchronous TCP listeners and streams for IPv4 and IPv6: bind,
   accept, connect, read, write, and reading and setting the IP time-to-live. Setting an invalid
   time-to-live shall be reported as an error.

.. comp_req:: UDP Networking
   :id: comp_req__kyron_runtime__udp
   :reqtype: Interface
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]

   The runtime shall provide asynchronous UDP sockets for IPv4 and IPv6: bind, connect, send and
   receive, send to and receive from an address, and reading and setting the IP time-to-live.
   Sending on an unconnected socket without a destination address, and setting an invalid
   time-to-live, shall be reported as errors.

.. comp_req:: Safety API Availability
   :id: comp_req__kyron_runtime__safety_api
   :reqtype: Interface
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]

   Without a safety worker in the execution engine, the safety API shall run tasks like the
   regular API. ``kyron::safety::ensure_safety_enabled`` shall report a non-recoverable error
   when the engine has no safety worker or when it is called outside the runtime.

.. comp_req:: Safety Worker Error Handling
   :id: comp_req__kyron_runtime__safety_err_handling
   :reqtype: Functional
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :satisfied_by: comp__kyron_runtime[version==1]

   When a safety task completes with an error, and the task awaiting its result is waiting for
   it at that moment, the runtime shall continue the awaiting task on the safety worker thread.

Overview
~~~~~~~~

.. needtable::
   :types: comp_req
   :filter: "comp__kyron_runtime" in satisfied_by
   :columns: id;title;safety;security;status;derived_from
   :style: table

Parent Feature Requirements
---------------------------

.. needtable::
   :types: feat_req
   :filter: id.startswith("feat_req__orchestration__exec_") and safety == "QM" and status == "valid"
   :columns: id;title;safety;status
   :style: table

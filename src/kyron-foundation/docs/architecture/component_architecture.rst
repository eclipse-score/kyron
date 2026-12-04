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

.. _kyron_foundation_architecture:

Kyron Foundation Component Architecture
=======================================

.. document:: Kyron Foundation Component Architecture
   :id: doc__kyron_foundation_architecture
   :status: draft
   :version: 1
   :safety: QM
   :security: YES
   :realizes: wp__component_arch[version==1]

.. comp:: Kyron Foundation
   :id: comp__kyron_foundation
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :belongs_to: feat__orchestration[version==1]

Overview
--------

Kyron Foundation provides the containers, synchronisation and threading primitives that
:need:`comp__kyron_runtime` is built on. It has no own runtime behaviour: every function runs on
the thread of its caller. It builds on the iceoryx2 building-block crates (``iceoryx2_bb_*``)
for vectors, lock-free structures and memory allocation.

Static Architecture
-------------------

.. comp_arc_sta:: Kyron Foundation Static View
   :id: comp_arc_sta__kyron_foundation__static_view
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :belongs_to: comp__kyron_foundation[version==1]

   .. needarch::
      :scale: 50
      :align: center

      {{ draw_component(need(), needs) }}

   .. uml::

      @startuml
      [Kyron Runtime] as rt
      package "Kyron Foundation" {
         [Containers] as con
         [Synchronisation\n(atomics, UnsafeCell)] as syn
         [Threading] as thr
         [Base and macros] as bas
         [Prelude] as pre
      }
      [iceoryx2 building blocks\n(iceoryx2_bb_*)] as ice
      rt --> con : task queues\n(SpmcStealQueue, MpmcQueue,\nTriggerQueue)
      rt --> thr : ThreadWaitBarrier\n(engine start-up)
      rt --> bas : FastRand (steal start index),\nnot_recoverable_error!
      rt --> syn : atomics
      rt --> pre : logging, iceoryx2 types
      con --> syn
      con --> pre
      con --> ice : vectors, memory
      thr --> pre
      bas ..> pre : logging
      pre --> ice : re-export\n(QNX 8 variants on QNX)
      note bottom of syn: Loom counterparts\nin Loom builds
      @enduml

The component is structured into the following parts.

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Part
     - Responsibility
   * - Containers (``src/containers``)
     - ``SpmcStealQueue`` (the local task queue of an async worker, with work stealing),
       ``MpmcQueue`` (the global task queue), ``TriggerQueue`` (a bounded queue with a blocking
       consumer, used by the safety worker and by every dedicated worker), ``GrowableVec``, the intrusive linked list and the
       reusable object and vector pools.
   * - Synchronisation (``src/sync``, ``src/cell``)
     - Atomics and an ``UnsafeCell`` wrapper. Both switch to their Loom counterparts in Loom
       builds, so that the concurrency tests check every interleaving.
   * - Threading (``src/threading``)
     - ``ThreadWaitBarrier``: an execution engine waits until all its worker threads are ready.
   * - Base and macros (``src/base``, ``src/macros``)
     - A fast pseudo-random generator (the start index for work stealing) and
       ``not_recoverable_error!``, which logs a broken invariant and panics. It does not abort by
       itself, so the panic can be caught on an application thread.
   * - Prelude (``src/prelude.rs``)
     - Re-exports the iceoryx2 building blocks (the QNX 8 variants on QNX) and the logging
       macros.

Dynamic Architecture
--------------------

.. comp_arc_dyn:: Task Queue Push, Overflow and Steal
   :id: comp_arc_dyn__kyron_foundation__task_queues
   :security: YES
   :safety: QM
   :status: valid
   :version: 1
   :belongs_to: comp__kyron_foundation[version==1]

   How the runtime uses the foundation task queues. Each async worker owns one
   ``SpmcStealQueue``; the execution engine owns one ``MpmcQueue``.

   .. uml::

      @startuml
      participant "Owning async worker" as owner
      participant "SpmcStealQueue\n(local, single producer)" as local
      participant "MpmcQueue\n(global)" as global
      participant "Stealing async worker" as thief

      == Push ==
      owner -> local: push(task, global)
      alt local queue full
         local -> global: move part of the local queue
         alt nothing could be moved (global queue full)
            local --> owner: Err(task)
         else
            local -> local: retry push(task)
            local --> owner: Ok, or Err(task) if a steal\nin progress still blocks the slot
         end
      else
         local --> owner: Ok
      end

      == Take ==
      opt every 16th task
         owner -> local: fetch_from(global)
         local -> global: take a batch
         global --> local: tasks
         local --> owner: number of moved tasks
      end
      owner -> local: pop(): oldest task first
      local --> owner: task, or none

      == Steal ==
      thief -> local: steal_into(queue of the thief)
      local -> local: move at most half of the queue\ninto the queue of the thief
      local --> thief: number of stolen tasks
      @enduml

   The runtime panics on ``Err(task)`` (queue overflow), see
   :need:`comp_arc_dyn__kyron_runtime__task_lifecycle`.

Interfaces
----------

.. real_arc_int:: Kyron Foundation API
   :id: real_arc_int__kyron_foundation__api
   :security: NO
   :safety: QM
   :status: valid
   :version: 1
   :language: rust

   The public Rust API of ``kyron-foundation``: the ``containers``, ``sync``, ``cell``,
   ``threading``, ``base`` and ``macros`` modules and the ``prelude``. Its main users are the
   Kyron components. Applications use ``CommonErrors`` directly: it is the error type of
   ``kyron::JoinResult`` and of the channel operations. The contract of each type and function is documented in its
   rustdoc. Operations are added together with the component requirements.

pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_main.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_main.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E069 : Short_Integer; pragma Import (Ada, E069, "system__os_lib_E");
   E016 : Short_Integer; pragma Import (Ada, E016, "ada__exceptions_E");
   E012 : Short_Integer; pragma Import (Ada, E012, "system__soft_links_E");
   E010 : Short_Integer; pragma Import (Ada, E010, "system__exception_table_E");
   E035 : Short_Integer; pragma Import (Ada, E035, "ada__containers_E");
   E064 : Short_Integer; pragma Import (Ada, E064, "ada__io_exceptions_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "ada__numerics_E");
   E007 : Short_Integer; pragma Import (Ada, E007, "ada__strings_E");
   E053 : Short_Integer; pragma Import (Ada, E053, "ada__strings__maps_E");
   E056 : Short_Integer; pragma Import (Ada, E056, "ada__strings__maps__constants_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "interfaces__c_E");
   E019 : Short_Integer; pragma Import (Ada, E019, "system__exceptions_E");
   E080 : Short_Integer; pragma Import (Ada, E080, "system__object_reader_E");
   E047 : Short_Integer; pragma Import (Ada, E047, "system__dwarf_lines_E");
   E099 : Short_Integer; pragma Import (Ada, E099, "system__soft_links__initialize_E");
   E034 : Short_Integer; pragma Import (Ada, E034, "system__traceback__symbolic_E");
   E226 : Short_Integer; pragma Import (Ada, E226, "ada__assertions_E");
   E103 : Short_Integer; pragma Import (Ada, E103, "ada__strings__utf_encoding_E");
   E111 : Short_Integer; pragma Import (Ada, E111, "ada__tags_E");
   E005 : Short_Integer; pragma Import (Ada, E005, "ada__strings__text_buffers_E");
   E191 : Short_Integer; pragma Import (Ada, E191, "gnat_E");
   E123 : Short_Integer; pragma Import (Ada, E123, "ada__streams_E");
   E140 : Short_Integer; pragma Import (Ada, E140, "system__file_control_block_E");
   E139 : Short_Integer; pragma Import (Ada, E139, "system__finalization_root_E");
   E137 : Short_Integer; pragma Import (Ada, E137, "ada__finalization_E");
   E136 : Short_Integer; pragma Import (Ada, E136, "system__file_io_E");
   E186 : Short_Integer; pragma Import (Ada, E186, "system__storage_pools_E");
   E184 : Short_Integer; pragma Import (Ada, E184, "system__finalization_masters_E");
   E216 : Short_Integer; pragma Import (Ada, E216, "system__storage_pools__subpools_E");
   E243 : Short_Integer; pragma Import (Ada, E243, "ada__strings__unbounded_E");
   E176 : Short_Integer; pragma Import (Ada, E176, "ada__calendar_E");
   E132 : Short_Integer; pragma Import (Ada, E132, "ada__text_io_E");
   E188 : Short_Integer; pragma Import (Ada, E188, "system__pool_global_E");
   E250 : Short_Integer; pragma Import (Ada, E250, "system__regexp_E");
   E233 : Short_Integer; pragma Import (Ada, E233, "ada__directories_E");
   E117 : Short_Integer; pragma Import (Ada, E117, "aunit_E");
   E119 : Short_Integer; pragma Import (Ada, E119, "aunit__memory_E");
   E166 : Short_Integer; pragma Import (Ada, E166, "aunit__memory__utils_E");
   E163 : Short_Integer; pragma Import (Ada, E163, "ada_containers__aunit_lists_E");
   E182 : Short_Integer; pragma Import (Ada, E182, "aunit__tests_E");
   E170 : Short_Integer; pragma Import (Ada, E170, "aunit__time_measure_E");
   E168 : Short_Integer; pragma Import (Ada, E168, "aunit__test_results_E");
   E161 : Short_Integer; pragma Import (Ada, E161, "aunit__assertions_E");
   E157 : Short_Integer; pragma Import (Ada, E157, "aunit__test_filters_E");
   E159 : Short_Integer; pragma Import (Ada, E159, "aunit__simple_test_cases_E");
   E121 : Short_Integer; pragma Import (Ada, E121, "aunit__reporter_E");
   E204 : Short_Integer; pragma Import (Ada, E204, "aunit__reporter__text_E");
   E229 : Short_Integer; pragma Import (Ada, E229, "aunit__test_cases_E");
   E212 : Short_Integer; pragma Import (Ada, E212, "aunit__test_suites_E");
   E210 : Short_Integer; pragma Import (Ada, E210, "aunit__run_E");
   E257 : Short_Integer; pragma Import (Ada, E257, "fixture_reader_E");
   E266 : Short_Integer; pragma Import (Ada, E266, "ricemath_spectral_est__float_ops_E");
   E285 : Short_Integer; pragma Import (Ada, E285, "ricemath_spectral_est__frames_E");
   E279 : Short_Integer; pragma Import (Ada, E279, "ricemath_spectral_est__taper_E");
   E277 : Short_Integer; pragma Import (Ada, E277, "ricemath_spectral_est__multitaper_E");
   E287 : Short_Integer; pragma Import (Ada, E287, "ricemath_spectral_est__tone_E");
   E289 : Short_Integer; pragma Import (Ada, E289, "ricemath_spectral_est__uncertainty_E");
   E220 : Short_Integer; pragma Import (Ada, E220, "test_errors_E");
   E231 : Short_Integer; pragma Import (Ada, E231, "test_fixtures_E");
   E281 : Short_Integer; pragma Import (Ada, E281, "test_taper_E");
   E273 : Short_Integer; pragma Import (Ada, E273, "test_multitaper_E");
   E283 : Short_Integer; pragma Import (Ada, E283, "test_tone_frames_E");
   E214 : Short_Integer; pragma Import (Ada, E214, "test_suite_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      declare
         procedure F1;
         pragma Import (Ada, F1, "test_suite__finalize_body");
      begin
         E214 := E214 - 1;
         F1;
      end;
      E283 := E283 - 1;
      declare
         procedure F2;
         pragma Import (Ada, F2, "test_tone_frames__finalize_spec");
      begin
         F2;
      end;
      E273 := E273 - 1;
      declare
         procedure F3;
         pragma Import (Ada, F3, "test_multitaper__finalize_spec");
      begin
         F3;
      end;
      E281 := E281 - 1;
      declare
         procedure F4;
         pragma Import (Ada, F4, "test_taper__finalize_spec");
      begin
         F4;
      end;
      E231 := E231 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "test_fixtures__finalize_spec");
      begin
         F5;
      end;
      E220 := E220 - 1;
      declare
         procedure F6;
         pragma Import (Ada, F6, "test_errors__finalize_spec");
      begin
         F6;
      end;
      E257 := E257 - 1;
      declare
         procedure F7;
         pragma Import (Ada, F7, "fixture_reader__finalize_spec");
      begin
         F7;
      end;
      E212 := E212 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "aunit__test_suites__finalize_spec");
      begin
         F8;
      end;
      E229 := E229 - 1;
      declare
         procedure F9;
         pragma Import (Ada, F9, "aunit__test_cases__finalize_spec");
      begin
         F9;
      end;
      E204 := E204 - 1;
      declare
         procedure F10;
         pragma Import (Ada, F10, "aunit__reporter__text__finalize_spec");
      begin
         F10;
      end;
      E157 := E157 - 1;
      E159 := E159 - 1;
      declare
         procedure F11;
         pragma Import (Ada, F11, "aunit__simple_test_cases__finalize_spec");
      begin
         F11;
      end;
      declare
         procedure F12;
         pragma Import (Ada, F12, "aunit__test_filters__finalize_spec");
      begin
         F12;
      end;
      E161 := E161 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "aunit__assertions__finalize_spec");
      begin
         F13;
      end;
      E168 := E168 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "aunit__test_results__finalize_spec");
      begin
         F14;
      end;
      declare
         procedure F15;
         pragma Import (Ada, F15, "aunit__tests__finalize_spec");
      begin
         E182 := E182 - 1;
         F15;
      end;
      declare
         procedure F16;
         pragma Import (Ada, F16, "ada__directories__finalize_body");
      begin
         E233 := E233 - 1;
         F16;
      end;
      declare
         procedure F17;
         pragma Import (Ada, F17, "ada__directories__finalize_spec");
      begin
         F17;
      end;
      E250 := E250 - 1;
      declare
         procedure F18;
         pragma Import (Ada, F18, "system__regexp__finalize_spec");
      begin
         F18;
      end;
      E188 := E188 - 1;
      declare
         procedure F19;
         pragma Import (Ada, F19, "system__pool_global__finalize_spec");
      begin
         F19;
      end;
      E132 := E132 - 1;
      declare
         procedure F20;
         pragma Import (Ada, F20, "ada__text_io__finalize_spec");
      begin
         F20;
      end;
      E243 := E243 - 1;
      declare
         procedure F21;
         pragma Import (Ada, F21, "ada__strings__unbounded__finalize_spec");
      begin
         F21;
      end;
      E216 := E216 - 1;
      declare
         procedure F22;
         pragma Import (Ada, F22, "system__storage_pools__subpools__finalize_spec");
      begin
         F22;
      end;
      E184 := E184 - 1;
      declare
         procedure F23;
         pragma Import (Ada, F23, "system__finalization_masters__finalize_spec");
      begin
         F23;
      end;
      declare
         procedure F24;
         pragma Import (Ada, F24, "system__file_io__finalize_body");
      begin
         E136 := E136 - 1;
         F24;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E010 := E010 + 1;
      Ada.Containers'Elab_Spec;
      E035 := E035 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E064 := E064 + 1;
      Ada.Numerics'Elab_Spec;
      E025 := E025 + 1;
      Ada.Strings'Elab_Spec;
      E007 := E007 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E053 := E053 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E056 := E056 + 1;
      Interfaces.C'Elab_Spec;
      E040 := E040 + 1;
      System.Exceptions'Elab_Spec;
      E019 := E019 + 1;
      System.Object_Reader'Elab_Spec;
      E080 := E080 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E047 := E047 + 1;
      System.Os_Lib'Elab_Body;
      E069 := E069 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E099 := E099 + 1;
      E012 := E012 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E034 := E034 + 1;
      E016 := E016 + 1;
      Ada.Assertions'Elab_Spec;
      E226 := E226 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E103 := E103 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E111 := E111 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E005 := E005 + 1;
      Gnat'Elab_Spec;
      E191 := E191 + 1;
      Ada.Streams'Elab_Spec;
      E123 := E123 + 1;
      System.File_Control_Block'Elab_Spec;
      E140 := E140 + 1;
      System.Finalization_Root'Elab_Spec;
      E139 := E139 + 1;
      Ada.Finalization'Elab_Spec;
      E137 := E137 + 1;
      System.File_Io'Elab_Body;
      E136 := E136 + 1;
      System.Storage_Pools'Elab_Spec;
      E186 := E186 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E184 := E184 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E216 := E216 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E243 := E243 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E176 := E176 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E132 := E132 + 1;
      System.Pool_Global'Elab_Spec;
      E188 := E188 + 1;
      System.Regexp'Elab_Spec;
      E250 := E250 + 1;
      Ada.Directories'Elab_Spec;
      Ada.Directories'Elab_Body;
      E233 := E233 + 1;
      E119 := E119 + 1;
      E117 := E117 + 1;
      E166 := E166 + 1;
      E163 := E163 + 1;
      Aunit.Tests'Elab_Spec;
      E182 := E182 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E170 := E170 + 1;
      Aunit.Test_Results'Elab_Spec;
      E168 := E168 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E161 := E161 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E159 := E159 + 1;
      E157 := E157 + 1;
      Aunit.Reporter'Elab_Spec;
      E121 := E121 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E204 := E204 + 1;
      Aunit.Test_Cases'Elab_Spec;
      E229 := E229 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E212 := E212 + 1;
      E210 := E210 + 1;
      Fixture_Reader'Elab_Spec;
      E257 := E257 + 1;
      E266 := E266 + 1;
      E285 := E285 + 1;
      E279 := E279 + 1;
      E277 := E277 + 1;
      E287 := E287 + 1;
      E289 := E289 + 1;
      Test_Errors'Elab_Spec;
      Test_Errors'Elab_Body;
      E220 := E220 + 1;
      Test_Fixtures'Elab_Spec;
      Test_Fixtures'Elab_Body;
      E231 := E231 + 1;
      Test_Taper'Elab_Spec;
      Test_Taper'Elab_Body;
      E281 := E281 + 1;
      Test_Multitaper'Elab_Spec;
      Test_Multitaper'Elab_Body;
      E273 := E273 + 1;
      Test_Tone_Frames'Elab_Spec;
      Test_Tone_Frames'Elab_Body;
      E283 := E283 + 1;
      Test_Suite'Elab_Body;
      E214 := E214 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_test_main");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/fixture_reader.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/test_errors.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/test_fixtures.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/test_taper.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/test_multitaper.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/test_tone_frames.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/test_suite.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/test_main.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-155847-d33f6824ff6d41cc83f6787ebec6e112/demand-7fe19793650e4920ae6d895d4c1710c4-20261223-210830/work/ada/obj/libdir/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -lm
   --   -ldl
--  END Object file/option list   

end ada_main;

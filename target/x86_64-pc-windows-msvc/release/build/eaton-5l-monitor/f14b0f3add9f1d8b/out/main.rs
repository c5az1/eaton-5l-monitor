mod slint_generatedMainWindow {
     # ! [allow (non_snake_case , non_camel_case_types)] # ! [allow (unused)] # ! [allow (clippy :: all , clippy :: pedantic , clippy :: nursery)] # ! [allow (unknown_lints , if_let_rescope , tail_expr_drop_order)] 
    use slint :: private_unstable_api :: re_exports as sp ;
     use sp :: {
         RepeatedItemTree as _ , ModelExt as _ , Model as _ , ItemTree as _ }
     ;
     const _THE_SAME_VERSION_MUST_BE_USED_FOR_THE_COMPILER_AND_THE_RUNTIME : slint :: VersionCheck_1_19_1 = slint :: VersionCheck_1_19_1 ;
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] pub struct InnerMainWindow {
         pub (super) root_1 : sp :: r#WindowItem , pub (super) empty_3 : sp :: r#Empty , pub (super) text_4 : sp :: r#SimpleText , pub (super) text_5 : sp :: r#SimpleText , pub (super) text_6 : sp :: r#SimpleText 
        , pub (super) empty_7 : sp :: r#Empty , pub (super) text_13 : sp :: r#SimpleText , pub (super) rectangle_14 : sp :: r#BasicBorderRectangle , pub (super) empty_16 : sp :: r#Empty , pub (super) text_17 : 
        sp :: r#SimpleText , pub (super) text_18 : sp :: r#SimpleText , pub (super) empty_19 : sp :: r#Empty , pub (super) text_20 : sp :: r#SimpleText , pub (super) text_21 : sp :: r#SimpleText , pub (super) 
        empty_22 : sp :: r#Empty , pub (super) text_23 : sp :: r#SimpleText , pub (super) text_24 : sp :: r#SimpleText , pub (super) text_25 : sp :: r#SimpleText , pub (super) rectangle_26 : sp :: r#BasicBorderRectangle 
        , pub (super) text_27 : sp :: r#SimpleText , pub (super) text_28 : sp :: r#SimpleText , pub (super) root_1_app_version : sp :: Property < sp :: SharedString > , pub (super) root_1_battery_capacity : sp 
        :: Property < sp :: SharedString > , pub (super) root_1_battery_voltage : sp :: Property < sp :: SharedString > , pub (super) root_1_connection_status : sp :: Property < sp :: SharedString > , pub (super) 
        root_1_empty_15_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord > > , pub (super) root_1_empty_15_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , pub (super) root_1_empty_16_layout_cache 
        : sp :: Property < sp :: SharedVector < sp :: Coord > > , pub (super) root_1_empty_16_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , pub (super) root_1_empty_19_layout_cache : sp :: Property < sp 
        :: SharedVector < sp :: Coord > > , pub (super) root_1_empty_19_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , pub (super) root_1_empty_2_layout_cache : sp :: Property < sp :: SharedVector < sp :: 
        Coord > > , pub (super) root_1_empty_22_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord > > , pub (super) root_1_empty_22_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , pub (super) 
        root_1_empty_3_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord > > , pub (super) root_1_empty_3_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , pub (super) root_1_empty_7_layout_cache_h 
        : sp :: Property < sp :: SharedVector < sp :: Coord > > , pub (super) root_1_empty_7_layout_cache_v : sp :: Property < sp :: SharedVector < sp :: Coord > > , pub (super) root_1_empty_7_layout_organized_data 
        : sp :: Property < sp :: SharedVector < u16 > > , pub (super) root_1_empty_7_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , pub (super) root_1_frequency : sp :: Property < sp :: SharedString > , 
        pub (super) root_1_input_voltage : sp :: Property < sp :: SharedString > , pub (super) root_1_load_percentage : sp :: Property < sp :: SharedString > , pub (super) root_1_operating_mode : sp :: Property 
        < sp :: SharedString > , pub (super) root_1_output_voltage : sp :: Property < sp :: SharedString > , pub (super) root_1_text_27_implicit_layoutinfo_h : sp :: Property < sp :: LayoutInfo > , pub (super) 
        root_1_text_27_implicit_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , pub (super) repeater0 : sp :: Repeater < InnerMainWindow_root_1_rectangle_8 > , pub (super) self_weak : sp :: OnceCell < sp 
        :: VWeakMapped < sp :: ItemTreeVTable , InnerMainWindow >> , pub (super) globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , pub (super) tree_index : :: core :: cell :: Cell < u32 > , pub (super) 
        tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerMainWindow {
         pub (super) fn globals (& self) -> & sp :: Rc < SharedGlobals > {
             self . globals . get () . unwrap () }
         pub (super) fn origin_rc (& self) -> sp :: ItemTreeRc {
             sp :: VRcMapped :: origin (& self . self_weak . get () . unwrap () . upgrade () . unwrap ()) }
         pub (super) fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) -> :: core :: result :: Result 
        < () , slint :: PlatformError > {
             let _self = self_rc . as_pin_ref () ;
             let _ = _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             let _ = _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             _self . repeater0 . set_model_binding ({
                 let self_weak = sp :: VRcMapped :: downgrade (& self_rc) ;
                 move || {
                     let self_rc = self_weak . upgrade () . unwrap () ;
                     let _self = self_rc . as_pin_ref () ;
                     (sp :: ModelRc :: new (sp :: VecModel :: < (sp :: SharedString , sp :: SharedString ,) > :: from (sp :: vec ! [((sp :: SharedString :: from ("INPUT VOLTAGE")) , ((InnerMainWindow :: FIELD_OFFSETS . root_1_input_voltage 
                    ()) . apply_pin (_self) . get ()) ,) as _ , ((sp :: SharedString :: from ("OUTPUT VOLTAGE")) , ((InnerMainWindow :: FIELD_OFFSETS . root_1_output_voltage ()) . apply_pin (_self) . get ()) ,) as _ , ((sp 
                    :: SharedString :: from ("BATTERY")) , ((InnerMainWindow :: FIELD_OFFSETS . root_1_battery_capacity ()) . apply_pin (_self) . get ()) ,) as _ , ((sp :: SharedString :: from ("UPS LOAD")) , ((InnerMainWindow 
                    :: FIELD_OFFSETS . root_1_load_percentage ()) . apply_pin (_self) . get ()) ,) as _]))) as _ }
                 }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_app_version ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1 () + sp :: r#WindowItem :: FIELD_OFFSETS . r#background ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4279243804f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_battery_capacity ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("--%")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_battery_voltage ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("-- V")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_connection_status ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Disconnected")) as sp :: SharedString }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedVector < sp :: Coord > {
                         (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                                 r#constraint : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_16_layoutinfo_v ()) . apply_pin (_self) . get () as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_19_layoutinfo_v ()) . apply_pin (_self) . get () as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_22_layoutinfo_v ()) . apply_pin (_self) . get () as _ , .. :: core :: default :: Default :: default () }
                            ]) as _ , r#padding : sp :: Padding {
                                 r#begin : 16f64 as _ , r#end : 16f64 as _ , }
                             as _ , r#size : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [9usize] as _ , r#spacing : 14f64 as _ , }
                         as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layoutinfo_v ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LayoutInfo {
                         (sp :: r#box_layout_info (sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                             r#constraint : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_16_layoutinfo_v ()) . apply_pin (_self) . get () as _ , .. :: core :: default :: Default :: default () }
                         , sp :: LayoutItemInfo {
                             r#constraint : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_19_layoutinfo_v ()) . apply_pin (_self) . get () as _ , .. :: core :: default :: Default :: default () }
                         , sp :: LayoutItemInfo {
                             r#constraint : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_22_layoutinfo_v ()) . apply_pin (_self) . get () as _ , .. :: core :: default :: Default :: default () }
                        ]) as _ , 14f64 as _ , & sp :: Padding {
                             r#begin : 16f64 as _ , r#end : 16f64 as _ , }
                         as _ , sp :: r#LayoutAlignment :: r#Stretch as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_16_layout_cache ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedVector < sp :: Coord > {
                         (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_17 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 15u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_18 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 16u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                            ]) as _ , r#padding : sp :: Padding {
                                 r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                             as _ , r#size : 820f64 as _ , r#spacing : 0f64 as _ , }
                         as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_16_layoutinfo_v ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LayoutInfo {
                         (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_17 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                            () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 15u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                         , sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_18 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                            () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 16u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                        ]) as _ , & sp :: Padding {
                             r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                         as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_19_layout_cache ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedVector < sp :: Coord > {
                         (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_20 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 17u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_21 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 18u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                            ]) as _ , r#padding : sp :: Padding {
                                 r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                             as _ , r#size : 820f64 as _ , r#spacing : 0f64 as _ , }
                         as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_19_layoutinfo_v ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LayoutInfo {
                         (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_20 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                            () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 17u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                         , sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_21 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                            () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 18u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                        ]) as _ , & sp :: Padding {
                             r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                         as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedVector < sp :: Coord > {
                         (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                                 r#constraint : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_3_layoutinfo_v ()) . apply_pin (_self) . get () as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_6 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 2u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layoutinfo_v ()) . apply_pin (_self) . get () as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_13 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 4u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : (((sp :: LayoutInfo {
                                     r#max : 340282346638528860000000000000000000000f64 as _ , r#max_percent : 100f64 as _ , r#min : 0f64 as _ , r#min_percent : 0f64 as _ , r#preferred : 0f64 as _ , r#stretch : 1f64 as _ , }
                                )) + (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layoutinfo_v ()) . apply_pin (_self) . get ()))) as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_25 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 6u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : {
                                     let r#layout_info = ((sp :: LayoutInfo {
                                         r#max : 340282346638528860000000000000000000000f64 as _ , r#max_percent : 100f64 as _ , r#min : 0f64 as _ , r#min_percent : 0f64 as _ , r#preferred : 0f64 as _ , r#stretch : 1f64 as _ , }
                                    )) + (((InnerMainWindow :: FIELD_OFFSETS . root_1_text_27_implicit_layoutinfo_v ()) . apply_pin (_self) . get ())) ;
                                     sp :: LayoutInfo {
                                         r#max : (r#layout_info) . r#max as _ , r#max_percent : (r#layout_info) . r#max_percent as _ , r#min : 100f64 as _ , r#min_percent : (r#layout_info) . r#min_percent as _ , r#preferred : (r#layout_info) 
                                        . r#preferred as _ , r#stretch : (r#layout_info) . r#stretch as _ , }
                                     }
                                 as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_28 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 8u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                            ]) as _ , r#padding : sp :: Padding {
                                 r#begin : 24f64 as _ , r#end : 24f64 as _ , }
                             as _ , r#size : 620f64 as _ , r#spacing : 16f64 as _ , }
                         as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_22_layout_cache ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedVector < sp :: Coord > {
                         (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Stretch as _ , r#cells : sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_23 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 19u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_24 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 20u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                            ]) as _ , r#padding : sp :: Padding {
                                 r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                             as _ , r#size : 820f64 as _ , r#spacing : 0f64 as _ , }
                         as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_22_layoutinfo_v ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LayoutInfo {
                         (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_23 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                            () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 19u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                         , sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_24 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                            () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 20u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                        ]) as _ , & sp :: Padding {
                             r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                         as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_3_layout_cache ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedVector < sp :: Coord > {
                         (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#SpaceBetween as _ , r#cells : sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_4 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 9u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_5 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                                () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 10u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                            ]) as _ , r#padding : sp :: Padding {
                                 r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                             as _ , r#size : 852f64 as _ , r#spacing : 0f64 as _ , }
                         as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_3_layoutinfo_v ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LayoutInfo {
                         (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_4 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                            () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 9u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                         , sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_5 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl 
                            () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 10u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                        ]) as _ , & sp :: Padding {
                             r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                         as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_cache_h ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedVector < sp :: Coord > {
                         ({
                             let mut r#repeated_indices = [0u32 ;
                             2usize] ;
                             let mut r#repeater_steps = [0u32 ;
                             2usize / 2] ;
                             let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                             InnerMainWindow :: FIELD_OFFSETS . repeater0 () . apply_pin (_self) . track_instance_changes () ;
                             r#repeated_indices [0usize] = r#items_vec . len () as u32 ;
                             r#repeated_indices [0usize + 1] = _self . repeater0 . len () as u32 ;
                             r#repeater_steps [0usize] = 1usize as u32 ;
                             for i in 0 .. _self . repeater0 . len () {
                                 if let Some (sub_comp) = _self . repeater0 . instance_at (i) {
                                     items_vec . push (sub_comp . as_pin_ref () . layout_item_info (sp :: Orientation :: Horizontal , None)) ;
                                     }
                                 else {
                                     items_vec . push (:: core :: default :: Default :: default ()) ;
                                     }
                                 }
                             let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                             let r#repeated_indices = sp :: Slice :: from_slice (& r#repeated_indices) ;
                             let r#repeater_steps = sp :: Slice :: from_slice (& r#repeater_steps) ;
                             sp :: r#solve_grid_layout (& sp :: GridLayoutData {
                                 r#organized_data : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_organized_data ()) . apply_pin (_self) . get () as _ , r#padding : sp :: Padding {
                                     r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                                 as _ , r#size : 852f64 as _ , r#spacing : 12f64 as _ , }
                             as _ , r#cells as _ , sp :: r#Orientation :: r#Horizontal as _ , r#repeated_indices as _ , r#repeater_steps as _) }
                        ) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_cache_v ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedVector < sp :: Coord > {
                         ({
                             let mut r#repeated_indices = [0u32 ;
                             2usize] ;
                             let mut r#repeater_steps = [0u32 ;
                             2usize / 2] ;
                             let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                             InnerMainWindow :: FIELD_OFFSETS . repeater0 () . apply_pin (_self) . track_instance_changes () ;
                             r#repeated_indices [0usize] = r#items_vec . len () as u32 ;
                             r#repeated_indices [0usize + 1] = _self . repeater0 . len () as u32 ;
                             r#repeater_steps [0usize] = 1usize as u32 ;
                             for i in 0 .. _self . repeater0 . len () {
                                 if let Some (sub_comp) = _self . repeater0 . instance_at (i) {
                                     items_vec . push (sub_comp . as_pin_ref () . layout_item_info (sp :: Orientation :: Vertical , None)) ;
                                     }
                                 else {
                                     items_vec . push (:: core :: default :: Default :: default ()) ;
                                     }
                                 }
                             let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                             let r#repeated_indices = sp :: Slice :: from_slice (& r#repeated_indices) ;
                             let r#repeater_steps = sp :: Slice :: from_slice (& r#repeater_steps) ;
                             sp :: r#solve_grid_layout (& sp :: GridLayoutData {
                                 r#organized_data : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_organized_data ()) . apply_pin (_self) . get () as _ , r#padding : sp :: Padding {
                                     r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                                 as _ , r#size : (InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [5usize] as _ , r#spacing : 12f64 as _ , }
                             as _ , r#cells as _ , sp :: r#Orientation :: r#Vertical as _ , r#repeated_indices as _ , r#repeater_steps as _) }
                        ) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_organized_data ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedVector < u16 > {
                         ({
                             let mut r#repeated_indices = [0u32 ;
                             2usize] ;
                             let mut r#repeater_steps = [0u32 ;
                             2usize / 2] ;
                             let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                             let mut new_row = false ;
                             InnerMainWindow :: FIELD_OFFSETS . repeater0 () . apply_pin (_self) . track_instance_changes () ;
                             r#repeated_indices [0usize] = r#items_vec . len () as u32 ;
                             r#repeated_indices [0usize + 1] = _self . repeater0 . len () as u32 ;
                             r#repeater_steps [0usize] = 1usize as u32 ;
                             {
                                 let len = _self . repeater0 . len () ;
                                 let start_offset = items_vec . len () ;
                                 items_vec . extend (:: core :: iter :: repeat_with (:: core :: default :: Default :: default) . take (len * 1usize)) ;
                                 for i in 0 .. len {
                                     if let Some (sub_comp) = _self . repeater0 . instance_at (i) {
                                         let offset = start_offset + i * 1usize ;
                                         sub_comp . as_pin_ref () . grid_layout_input_data (new_row , & mut items_vec [offset .. offset + 1usize]) ;
                                         new_row = false ;
                                         }
                                     }
                                 }
                             let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                             let r#repeated_indices = sp :: Slice :: from_slice (& r#repeated_indices) ;
                             let r#repeater_steps = sp :: Slice :: from_slice (& r#repeater_steps) ;
                             sp :: r#organize_grid_layout (r#cells as _ , r#repeated_indices as _ , r#repeater_steps as _) }
                        ) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layoutinfo_v ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LayoutInfo {
                         ({
                             let mut r#repeated_indices = [0u32 ;
                             2usize] ;
                             let mut r#repeater_steps = [0u32 ;
                             2usize / 2] ;
                             let mut items_vec = sp :: Vec :: with_capacity (0usize + _self . repeater0 . len ()) ;
                             InnerMainWindow :: FIELD_OFFSETS . repeater0 () . apply_pin (_self) . track_instance_changes () ;
                             r#repeated_indices [0usize] = r#items_vec . len () as u32 ;
                             r#repeated_indices [0usize + 1] = _self . repeater0 . len () as u32 ;
                             r#repeater_steps [0usize] = 1usize as u32 ;
                             for i in 0 .. _self . repeater0 . len () {
                                 if let Some (sub_comp) = _self . repeater0 . instance_at (i) {
                                     items_vec . push (sub_comp . as_pin_ref () . layout_item_info (sp :: Orientation :: Vertical , None)) ;
                                     }
                                 else {
                                     items_vec . push (:: core :: default :: Default :: default ()) ;
                                     }
                                 }
                             let r#cells = sp :: Slice :: from_slice (& items_vec) ;
                             let r#repeated_indices = sp :: Slice :: from_slice (& r#repeated_indices) ;
                             let r#repeater_steps = sp :: Slice :: from_slice (& r#repeater_steps) ;
                             sp :: r#grid_layout_info ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_organized_data ()) . apply_pin (_self) . get () as _ , r#cells as _ , r#repeated_indices as _ , r#repeater_steps as 
                            _ , 12f64 as _ , & sp :: Padding {
                                 r#begin : 0f64 as _ , r#end : 0f64 as _ , }
                             as _ , sp :: r#Orientation :: r#Vertical as _) }
                        ) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . root_1_frequency ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("-- Hz")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1 () + sp :: r#WindowItem :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (620f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_input_voltage ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("-- V")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_load_percentage ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("--%")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_operating_mode ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Unknown")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_output_voltage ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("-- V")) as sp :: SharedString }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_text_27_implicit_layoutinfo_h ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LayoutInfo {
                         (sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_27 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () . window_adapter_impl () , & sp :: 
                        ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 21u32 - 1))) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . root_1_text_27_implicit_layoutinfo_v ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LayoutInfo {
                         (sp :: Item :: layout_info ((InnerMainWindow :: FIELD_OFFSETS . text_27 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . window_adapter_impl () , & sp :: 
                        ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 21u32 - 1))) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . root_1 () + sp :: r#WindowItem :: FIELD_OFFSETS . r#title ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Eaton 5L Monitor")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1 () + sp :: r#WindowItem :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (900f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_4 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4294047225f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_4 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_size ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (24f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_4 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ()) . apply_pin (_self) . set ({
                 (((700f64) as i32)) as i32 }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_4 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_4 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("EATON 5L MONITOR")) as sp :: SharedString }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_4 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_3_layout_cache ()) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_5 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4286834350f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_5 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_size ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (12f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_5 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_5 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedString {
                         ((InnerMainWindow :: FIELD_OFFSETS . root_1_connection_status ()) . apply_pin (_self) . get ()) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_5 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_3_layout_cache ()) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_6 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4287206824f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_6 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_size ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (11f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_6 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_6 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("POWER MONITORING")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_6 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (852f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_13 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4287206824f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_13 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_size ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (11f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_13 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [7usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_13 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("ELECTRICAL DETAILS")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_13 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (852f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . rectangle_14 () + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4279968560f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . rectangle_14 () + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_radius ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (10f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_17 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4289377733f64) as u32))) as slint :: Brush }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_17 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_17 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Battery Voltage")) as sp :: SharedString }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_17 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_16_layout_cache ()) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_18 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4294047225f64) as u32))) as slint :: Brush }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_18 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_18 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedString {
                         ((InnerMainWindow :: FIELD_OFFSETS . root_1_battery_voltage ()) . apply_pin (_self) . get ()) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_18 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_16_layout_cache ()) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_20 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4289377733f64) as u32))) as slint :: Brush }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_20 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_20 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Frequency")) as sp :: SharedString }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_20 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_19_layout_cache ()) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_21 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4294047225f64) as u32))) as slint :: Brush }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_21 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_21 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedString {
                         ((InnerMainWindow :: FIELD_OFFSETS . root_1_frequency ()) . apply_pin (_self) . get ()) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_21 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_19_layout_cache ()) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_23 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4289377733f64) as u32))) as slint :: Brush }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_23 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [5usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_23 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Operating Mode")) as sp :: SharedString }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_23 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_22_layout_cache ()) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_24 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4286834350f64) as u32))) as slint :: Brush }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_24 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [5usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_24 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedString {
                         ((InnerMainWindow :: FIELD_OFFSETS . root_1_operating_mode ()) . apply_pin (_self) . get ()) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_24 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_22_layout_cache ()) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_25 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4287206824f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_25 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_size ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (11f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_25 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [11usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_25 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("VOLTAGE HISTORY")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_25 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (852f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . rectangle_26 () + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4279968560f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . rectangle_26 () + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_radius ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (10f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4287206824f64) as u32))) as slint :: Brush }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((((InnerMainWindow :: FIELD_OFFSETS . root_1_text_27_implicit_layoutinfo_v ()) . apply_pin (_self) . get ()) . r#preferred as sp :: Coord) . max (((InnerMainWindow :: FIELD_OFFSETS 
                        . root_1_text_27_implicit_layoutinfo_v ()) . apply_pin (_self) . get ()) . r#min as sp :: Coord) as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ()) . apply_pin (_self) . set ({
                 (sp :: r#TextHorizontalAlignment :: r#Center) as sp :: r#TextHorizontalAlignment }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) . set ({
                 (sp :: SharedString :: from ("Voltage history chart - awaiting telemetry")) as sp :: SharedString }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ()) . apply_pin (_self) . set ({
                 (sp :: r#TextVerticalAlignment :: r#Center) as sp :: r#TextVerticalAlignment }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((((InnerMainWindow :: FIELD_OFFSETS . root_1_text_27_implicit_layoutinfo_h ()) . apply_pin (_self) . get ()) . r#preferred as sp :: Coord) . max (((InnerMainWindow :: FIELD_OFFSETS 
                        . root_1_text_27_implicit_layoutinfo_h ()) . apply_pin (_self) . get ()) . r#min as sp :: Coord) as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_28 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4284773515f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow :: FIELD_OFFSETS . text_28 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_size ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (10f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_28 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [15usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow :: FIELD_OFFSETS . text_28 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow > , _ : & ()) -> sp :: SharedString {
                         ((((sp :: SharedString :: from ("Eaton 5L | VID 0665 | PID 5161 | v"))) + (((InnerMainWindow :: FIELD_OFFSETS . root_1_app_version ()) . apply_pin (_self) . get ()) . as_str ()))) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow :: FIELD_OFFSETS . text_28 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (852f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             sp :: set_constant_properties (_self , {
                 const CONSTANT_PROPERTIES : [sp :: ErasedPropertyOffset < InnerMainWindow > ;
                 107usize] = [sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . root_1 () , sp :: r#WindowItem :: FIELD_OFFSETS . always_on_top ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . root_1 () , sp :: r#WindowItem :: FIELD_OFFSETS . r#background ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . root_1 () , sp :: r#WindowItem :: FIELD_OFFSETS . default_font_family ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS 
                . root_1 () , sp :: r#WindowItem :: FIELD_OFFSETS . default_font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . root_1 () , sp :: r#WindowItem 
                :: FIELD_OFFSETS . default_font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . root_1 () , sp :: r#WindowItem :: FIELD_OFFSETS . r#icon 
                ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . root_1 () , sp :: r#WindowItem :: FIELD_OFFSETS . no_frame ())) , sp :: ErasedPropertyOffset :: 
                new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . root_1 () , sp :: r#WindowItem :: FIELD_OFFSETS . resize_border_width ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . root_1 () , sp :: r#WindowItem :: FIELD_OFFSETS . r#title ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_4 
                () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_4 () , sp :: r#SimpleText :: FIELD_OFFSETS 
                . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_4 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_4 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_4 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . 
                text_4 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#text ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_4 () , sp :: r#SimpleText :: FIELD_OFFSETS 
                . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_5 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_5 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_5 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS 
                . text_5 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_5 () , sp :: r#SimpleText 
                :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_5 () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment 
                ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_6 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: 
                new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_6 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow 
                :: FIELD_OFFSETS . text_6 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_6 () , sp 
                :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_6 () , sp :: r#SimpleText :: FIELD_OFFSETS 
                . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_6 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#text ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_6 () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_6 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#width ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_13 
                () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_13 () , sp :: r#SimpleText :: FIELD_OFFSETS 
                . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_13 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_13 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_13 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS 
                . text_13 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#text ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_13 () , sp :: r#SimpleText :: 
                FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_13 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#width ())) 
                , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . rectangle_14 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . rectangle_14 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . rectangle_14 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_radius ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow 
                :: FIELD_OFFSETS . rectangle_14 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_width ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS 
                . text_17 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_17 () , sp :: r#SimpleText :: 
                FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_17 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , 
                sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_17 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_17 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_17 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#text ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_17 
                () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_18 () , sp :: r#SimpleText :: 
                FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_18 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp 
                :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_18 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp 
                :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_18 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_18 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS 
                . text_18 () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_20 () , sp :: r#SimpleText 
                :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_20 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , 
                sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_20 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new 
                (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_20 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_20 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS 
                . text_20 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#text ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_20 () , sp :: r#SimpleText :: 
                FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_21 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) 
                , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_21 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new 
                (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_21 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow 
                :: FIELD_OFFSETS . text_21 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_21 
                () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_21 () , sp :: r#SimpleText :: FIELD_OFFSETS 
                . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_23 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_23 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_23 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS 
                . text_23 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_23 () , sp :: r#SimpleText 
                :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_23 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#text ())) , sp 
                :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_23 () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: 
                new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_24 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow 
                :: FIELD_OFFSETS . text_24 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_24 () , sp 
                :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_24 () , sp :: r#SimpleText :: FIELD_OFFSETS 
                . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_24 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: 
                ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_24 () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new 
                (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_25 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow 
                :: FIELD_OFFSETS . text_25 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_25 () , sp 
                :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_25 () , sp :: r#SimpleText :: FIELD_OFFSETS 
                . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_25 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: 
                ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_25 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#text ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_25 () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS 
                . text_25 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#width ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . rectangle_26 () , sp :: r#BasicBorderRectangle 
                :: FIELD_OFFSETS . r#background ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . rectangle_26 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS 
                . border_color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . rectangle_26 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_radius 
                ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . rectangle_26 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_width ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_27 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_27 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS 
                . text_27 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_27 () , sp :: r#SimpleText 
                :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_27 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines 
                ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_27 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#text ())) , sp :: ErasedPropertyOffset :: 
                new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_27 () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_28 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . 
                text_28 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_28 () , sp :: r#SimpleText :: 
                FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_28 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment 
                ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_28 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow :: FIELD_OFFSETS . text_28 () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow :: FIELD_OFFSETS . text_28 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()))] ;
                 & CONSTANT_PROPERTIES }
            ) ;
             :: core :: result :: Result :: Ok (()) }
         pub (super) fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             let _self = self_rc . as_pin_ref () ;
             }
         pub (super) fn visit_dynamic_children (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult 
        {
             let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerMainWindow :: FIELD_OFFSETS . repeater0 () . apply_pin (_self) . visit (order , visitor) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         }
     impl sp :: ItemTree for InnerMainWindow {
         fn ensure_instantiated (self : :: core :: pin :: Pin < & Self >) -> bool {
             let _self = self ;
             let mut _changed = false ;
             {
                 _changed |= InnerMainWindow :: FIELD_OFFSETS . repeater0 () . apply_pin (_self) . ensure_updated (|| InnerMainWindow_root_1_rectangle_8 :: new (_self . self_weak . get () . unwrap () . clone ()) . unwrap 
                () . into ()) ;
                 }
             _changed }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             let _self = self ;
             match dyn_index {
                 0u32 => {
                     InnerMainWindow :: FIELD_OFFSETS . repeater0 () . apply_pin (_self) . track_instance_changes () ;
                     sp :: IndexRange :: from (_self . repeater0 . range ()) }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             let _self = self ;
             match dyn_index {
                 0u32 => {
                     if let Some (instance) = _self . repeater0 . instance_at (subtree_index) {
                         * result = sp :: VRc :: downgrade (& sp :: VRc :: into_dyn (instance)) ;
                         }
                     }
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => {
                     let r#layout_info = sp :: LayoutInfo {
                         r#max : 340282346638528860000000000000000000000f64 as _ , r#max_percent : 100f64 as _ , r#min : 0f64 as _ , r#min_percent : 0f64 as _ , r#preferred : 0f64 as _ , r#stretch : 0f64 as _ , }
                     ;
                     sp :: LayoutInfo {
                         r#max : 900f64 as _ , r#max_percent : (r#layout_info) . r#max_percent as _ , r#min : 900f64 as _ , r#min_percent : (r#layout_info) . r#min_percent as _ , r#preferred : 900f64 as _ , r#stretch : (r#layout_info) 
                        . r#stretch as _ , }
                     }
                 , sp :: Orientation :: Vertical => {
                     let r#layout_info = sp :: LayoutInfo {
                         r#max : 340282346638528860000000000000000000000f64 as _ , r#max_percent : 100f64 as _ , r#min : 0f64 as _ , r#min_percent : 0f64 as _ , r#preferred : 0f64 as _ , r#stretch : 0f64 as _ , }
                     ;
                     sp :: LayoutInfo {
                         r#max : 620f64 as _ , r#max_percent : (r#layout_info) . r#max_percent as _ , r#min : 620f64 as _ , r#min_percent : (r#layout_info) . r#min_percent as _ , r#preferred : 620f64 as _ , r#stretch : (r#layout_info) 
                        . r#stretch as _ , }
                     }
                 , }
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             let _self = self ;
             usize :: MAX }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => ((620f64) as sp :: Coord , (900f64) as sp :: Coord , (0f64) as sp :: Coord , (0f64) as sp :: Coord ,) , 1u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin 
                (_self) . get () [1usize]) as sp :: Coord , (852f64) as sp :: Coord , (24f64) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [0usize]) 
                as sp :: Coord ,) , 2u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [3usize]) as sp :: Coord , (852f64) as sp :: Coord , (24f64) as sp :: Coord 
                , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [2usize]) as sp :: Coord ,) , 3u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache 
                ()) . apply_pin (_self) . get () [5usize]) as sp :: Coord , (852f64) as sp :: Coord , (24f64) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . 
                get () [4usize]) as sp :: Coord ,) , 4u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [7usize]) as sp :: Coord , (852f64) as sp :: Coord , (24f64) 
                as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [6usize]) as sp :: Coord ,) , 5u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache 
                ()) . apply_pin (_self) . get () [9usize]) as sp :: Coord , (852f64) as sp :: Coord , (24f64) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . 
                get () [8usize]) as sp :: Coord ,) , 6u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [11usize]) as sp :: Coord , (852f64) as sp :: Coord , (24f64) 
                as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [10usize]) as sp :: Coord ,) , 7u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache 
                ()) . apply_pin (_self) . get () [13usize]) as sp :: Coord , (852f64) as sp :: Coord , (24f64) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) 
                . get () [12usize]) as sp :: Coord ,) , 8u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [15usize]) as sp :: Coord , (852f64) as sp :: Coord , 
                (24f64) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [14usize]) as sp :: Coord ,) , 9u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache 
                ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_3_layout_cache ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , ((InnerMainWindow 
                :: FIELD_OFFSETS . root_1_empty_3_layout_cache ()) . apply_pin (_self) . get () [0usize]) as sp :: Coord , (0f64) as sp :: Coord ,) , 10u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_2_layout_cache 
                ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_3_layout_cache ()) . apply_pin (_self) . get () [3usize]) as sp :: Coord , ((InnerMainWindow 
                :: FIELD_OFFSETS . root_1_empty_3_layout_cache ()) . apply_pin (_self) . get () [2usize]) as sp :: Coord , (0f64) as sp :: Coord ,) , 12u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache 
                ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , (820f64) as sp :: Coord , (16f64) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) 
                . get () [0usize]) as sp :: Coord ,) , 13u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [3usize]) as sp :: Coord , (820f64) as sp :: Coord , 
                (16f64) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [2usize]) as sp :: Coord ,) , 14u32 => (((InnerMainWindow :: FIELD_OFFSETS . 
                root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [5usize]) as sp :: Coord , (820f64) as sp :: Coord , (16f64) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache 
                ()) . apply_pin (_self) . get () [4usize]) as sp :: Coord ,) , 15u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , ((InnerMainWindow 
                :: FIELD_OFFSETS . root_1_empty_16_layout_cache ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_16_layout_cache ()) . apply_pin (_self) . get 
                () [0usize]) as sp :: Coord , (0f64) as sp :: Coord ,) , 16u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , ((InnerMainWindow 
                :: FIELD_OFFSETS . root_1_empty_16_layout_cache ()) . apply_pin (_self) . get () [3usize]) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_16_layout_cache ()) . apply_pin (_self) . get 
                () [2usize]) as sp :: Coord , (0f64) as sp :: Coord ,) , 17u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [3usize]) as sp :: Coord , ((InnerMainWindow 
                :: FIELD_OFFSETS . root_1_empty_19_layout_cache ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_19_layout_cache ()) . apply_pin (_self) . get 
                () [0usize]) as sp :: Coord , (0f64) as sp :: Coord ,) , 18u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [3usize]) as sp :: Coord , ((InnerMainWindow 
                :: FIELD_OFFSETS . root_1_empty_19_layout_cache ()) . apply_pin (_self) . get () [3usize]) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_19_layout_cache ()) . apply_pin (_self) . get 
                () [2usize]) as sp :: Coord , (0f64) as sp :: Coord ,) , 19u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [5usize]) as sp :: Coord , ((InnerMainWindow 
                :: FIELD_OFFSETS . root_1_empty_22_layout_cache ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_22_layout_cache ()) . apply_pin (_self) . get 
                () [0usize]) as sp :: Coord , (0f64) as sp :: Coord ,) , 20u32 => (((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_15_layout_cache ()) . apply_pin (_self) . get () [5usize]) as sp :: Coord , ((InnerMainWindow 
                :: FIELD_OFFSETS . root_1_empty_22_layout_cache ()) . apply_pin (_self) . get () [3usize]) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_22_layout_cache ()) . apply_pin (_self) . get 
                () [2usize]) as sp :: Coord , (0f64) as sp :: Coord ,) , 21u32 => (((InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) . get () . get 
                ()) as sp :: Coord , ((InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) . get () . get ()) as sp :: Coord , (((((((852f64) as f64) - 
                (((InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) . get () . get ()) as f64))) as f64) / ((2f64) as f64))) as sp :: Coord , ((((((((InnerMainWindow 
                :: FIELD_OFFSETS . root_1_empty_2_layout_cache ()) . apply_pin (_self) . get () [13usize]) as f64) - (((InnerMainWindow :: FIELD_OFFSETS . text_27 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) 
                . apply_pin (_self) . get () . get ()) as f64))) as f64) / ((2f64) as f64))) as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             let _self = self ;
             match index {
                 2u32 => sp :: r#AccessibleRole :: r#Text , 4u32 => sp :: r#AccessibleRole :: r#Text , 6u32 => sp :: r#AccessibleRole :: r#Text , 8u32 => sp :: r#AccessibleRole :: r#Text , 9u32 => sp :: r#AccessibleRole 
                :: r#Text , 10u32 => sp :: r#AccessibleRole :: r#Text , 15u32 => sp :: r#AccessibleRole :: r#Text , 16u32 => sp :: r#AccessibleRole :: r#Text , 17u32 => sp :: r#AccessibleRole :: r#Text , 18u32 => sp :: 
                r#AccessibleRole :: r#Text , 19u32 => sp :: r#AccessibleRole :: r#Text , 20u32 => sp :: r#AccessibleRole :: r#Text , 21u32 => sp :: r#AccessibleRole :: r#Text , _ => sp :: AccessibleRole :: default () 
                , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             let _self = self ;
             match (index , what) {
                 (2u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = sp :: SharedString :: from ("POWER MONITORING") ;
                     true }
                 (4u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = sp :: SharedString :: from ("ELECTRICAL DETAILS") ;
                     true }
                 (6u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = sp :: SharedString :: from ("VOLTAGE HISTORY") ;
                     true }
                 (8u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = (InnerMainWindow :: FIELD_OFFSETS . text_28 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) . get () ;
                     true }
                 (9u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = sp :: SharedString :: from ("EATON 5L MONITOR") ;
                     true }
                 (10u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = (InnerMainWindow :: FIELD_OFFSETS . root_1_connection_status ()) . apply_pin (_self) . get () ;
                     true }
                 (15u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = sp :: SharedString :: from ("Battery Voltage") ;
                     true }
                 (16u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = (InnerMainWindow :: FIELD_OFFSETS . root_1_battery_voltage ()) . apply_pin (_self) . get () ;
                     true }
                 (17u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = sp :: SharedString :: from ("Frequency") ;
                     true }
                 (18u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = (InnerMainWindow :: FIELD_OFFSETS . root_1_frequency ()) . apply_pin (_self) . get () ;
                     true }
                 (19u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = sp :: SharedString :: from ("Operating Mode") ;
                     true }
                 (20u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = (InnerMainWindow :: FIELD_OFFSETS . root_1_operating_mode ()) . apply_pin (_self) . get () ;
                     true }
                 (21u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = sp :: SharedString :: from ("Voltage history chart - awaiting telemetry") ;
                     true }
                 _ => false , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (& sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor 
            , & mut | order , visitor , dyn_index | self . visit_dynamic_children (dyn_index , order , visitor) ,) ;
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             slint :: private_unstable_api :: get_item_ref (self , Self :: item_tree () , Self :: item_array () , index) }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             false }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn element_testable_properties (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn element_testable_property_value (self : :: core :: pin :: Pin < & Self > , _index : u32 , _property_name : sp :: Slice < '_ , u8 > , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         fn slint_context (self : :: core :: pin :: Pin < & Self > , result : & mut sp :: Option < sp :: SlintContext > ,) {
             * result = sp :: Some (self . globals . get () . unwrap () . context () . clone ()) ;
             }
         }
     # [derive (sp :: FieldOffsets , Default)] # [const_field_offset (sp :: const_field_offset)] # [repr (C)] # [pin_drop] pub struct InnerMainWindow_root_1_rectangle_8 {
         pub (super) rectangle_8 : sp :: r#BasicBorderRectangle , pub (super) text_10 : sp :: r#SimpleText , pub (super) text_11 : sp :: r#SimpleText , pub (super) r#model_data : sp :: Property < (sp :: SharedString 
        , sp :: SharedString ,) > , pub (super) r#model_index : sp :: Property < i32 > , pub (super) rectangle_8_empty_9_layout_cache : sp :: Property < sp :: SharedVector < sp :: Coord > > , pub (super) rectangle_8_empty_9_layoutinfo_h 
        : sp :: Property < sp :: LayoutInfo > , pub (super) rectangle_8_empty_9_layoutinfo_v : sp :: Property < sp :: LayoutInfo > , pub (super) rectangle_8_height : sp :: Property < sp :: LogicalLength > , pub 
        (super) rectangle_8_width : sp :: Property < sp :: LogicalLength > , pub (super) self_weak : sp :: OnceCell < sp :: VWeakMapped < sp :: ItemTreeVTable , InnerMainWindow_root_1_rectangle_8 >> , pub (super) 
        parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerMainWindow > , pub (super) globals : sp :: OnceCell < sp :: Rc < SharedGlobals >> , pub (super) tree_index : :: core :: cell :: Cell < u32 > 
        , pub (super) tree_index_of_first_child : :: core :: cell :: Cell < u32 > , }
     impl InnerMainWindow_root_1_rectangle_8 {
         pub (super) fn globals (& self) -> & sp :: Rc < SharedGlobals > {
             self . globals . get () . unwrap () }
         pub (super) fn origin_rc (& self) -> sp :: ItemTreeRc {
             sp :: VRcMapped :: origin (& self . self_weak . get () . unwrap () . upgrade () . unwrap ()) }
         pub (super) fn init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self > , globals : sp :: Rc < SharedGlobals > , tree_index : u32 , tree_index_of_first_child : u32) -> :: core :: result :: Result 
        < () , slint :: PlatformError > {
             let _self = self_rc . as_pin_ref () ;
             let _ = _self . self_weak . set (sp :: VRcMapped :: downgrade (& self_rc)) ;
             let _ = _self . globals . set (globals) ;
             _self . tree_index . set (tree_index) ;
             _self . tree_index_of_first_child . set (tree_index_of_first_child) ;
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8 () + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4279968560f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8 () + sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_radius ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (10f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layout_cache ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: SharedVector < sp :: Coord > {
                         (sp :: r#solve_box_layout (& sp :: BoxLayoutData {
                             r#alignment : sp :: r#LayoutAlignment :: r#Center as _ , r#cells : sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . 
                                window_adapter_impl () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 1u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                             , sp :: LayoutItemInfo {
                                 r#constraint : sp :: Item :: layout_info ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . 
                                window_adapter_impl () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 2u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                            ]) as _ , r#padding : sp :: Padding {
                                 r#begin : 16f64 as _ , r#end : 16f64 as _ , }
                             as _ , r#size : (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_height ()) . apply_pin (_self) . get () . get () as _ , r#spacing : 0f64 as _ , }
                         as _ , sp :: Slice :: from_slice (& []) as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layoutinfo_h ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: LayoutInfo {
                         (sp :: r#box_layout_info_ortho (sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () 
                            . window_adapter_impl () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 1u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                         , sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 ()) . apply_pin (_self) , sp :: Orientation :: Horizontal , - 1f64 as _ , & _self . globals () 
                            . window_adapter_impl () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 2u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                        ]) as _ , & sp :: Padding {
                             r#begin : 16f64 as _ , r#end : 16f64 as _ , }
                         as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layoutinfo_v ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: LayoutInfo {
                         (sp :: r#box_layout_info (sp :: Slice :: from_slice (& [sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . 
                            window_adapter_impl () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 1u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                         , sp :: LayoutItemInfo {
                             r#constraint : sp :: Item :: layout_info ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 ()) . apply_pin (_self) , sp :: Orientation :: Vertical , - 1f64 as _ , & _self . globals () . 
                            window_adapter_impl () , & sp :: ItemRc :: new (_self . origin_rc () , _self . tree_index_of_first_child . get () + 2u32 - 1)) as _ , .. :: core :: default :: Default :: default () }
                        ]) as _ , 0f64 as _ , & sp :: Padding {
                             r#begin : 16f64 as _ , r#end : 16f64 as _ , }
                         as _ , sp :: r#LayoutAlignment :: r#Center as _)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new (match match & _self . parent . upgrade () {
                             Some (x) => Some ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_cache_v ()) . apply_pin (x . as_pin_ref ())) , None => None }
                         {
                             Some (x) => {
                                 let cache = x . get () ;
                                 cache . get (0usize) . and_then (| base | cache . get (* base as usize + (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_index ()) . apply_pin (_self) . get () as usize * (2f64 as usize) 
                                + 1usize)) . copied () . unwrap_or (0 as _) }
                             , None => :: core :: default :: Default :: default () }
                         as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new (match match & _self . parent . upgrade () {
                             Some (x) => Some ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_cache_h ()) . apply_pin (x . as_pin_ref ())) , None => None }
                         {
                             Some (x) => {
                                 let cache = x . get () ;
                                 cache . get (0usize) . and_then (| base | cache . get (* base as usize + (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_index ()) . apply_pin (_self) . get () as usize * (2f64 as usize) 
                                + 1usize)) . copied () . unwrap_or (0 as _) }
                             , None => :: core :: default :: Default :: default () }
                         as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4287206824f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_size ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (11f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layout_cache ()) . apply_pin (_self) . get () [1usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: SharedString {
                         (((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_data ()) . apply_pin (_self) . get ()) . 0) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((((((((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_width ()) . apply_pin (_self) . get () . get ()) as f64) - ((16f64) as f64))) as f64) - ((16f64) as 
                        f64)) as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#color ()) . apply_pin (_self) . set ({
                 (slint :: Brush :: SolidColor (sp :: Color :: from_argb_encoded ((4294047225f64) as u32))) as slint :: Brush }
            ) ;
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_size ()) . apply_pin (_self) . set ({
                 (sp :: LogicalLength :: new (28f64 as sp :: Coord)) as sp :: LogicalLength }
            ) ;
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () + sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ()) . apply_pin (_self) . set ({
                 (((700f64) as i32)) as i32 }
            ) ;
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#height ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layout_cache ()) . apply_pin (_self) . get () [3usize] as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#text ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: SharedString {
                         (((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_data ()) . apply_pin (_self) . get ()) . 1) as _ }
                     binding }
                ) ;
                 }
             {
                 sp :: set_property_binding_erased ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () + sp :: r#SimpleText :: FIELD_OFFSETS . r#width ()) . apply_pin (_self) , & self_rc , {
                     fn binding (_self : :: core :: pin :: Pin < & InnerMainWindow_root_1_rectangle_8 > , _ : & ()) -> sp :: LogicalLength {
                         (sp :: LogicalLength :: new ((((((((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_width ()) . apply_pin (_self) . get () . get ()) as f64) - ((16f64) as f64))) as f64) - ((16f64) as 
                        f64)) as sp :: Coord)) as _ }
                     binding }
                ) ;
                 }
             sp :: set_constant_properties (_self , {
                 const CONSTANT_PROPERTIES : [sp :: ErasedPropertyOffset < InnerMainWindow_root_1_rectangle_8 > ;
                 16usize] = [sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . r#background 
                ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_color 
                ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_radius 
                ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8 () , sp :: r#BasicBorderRectangle :: FIELD_OFFSETS . border_width 
                ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 () , sp :: r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets 
                (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 
                :: FIELD_OFFSETS . text_10 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS 
                . text_10 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 () , 
                sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () , sp :: 
                r#SimpleText :: FIELD_OFFSETS . r#color ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () , sp :: r#SimpleText :: FIELD_OFFSETS 
                . font_size ())) , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () , sp :: r#SimpleText :: FIELD_OFFSETS . font_weight ())) 
                , sp :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () , sp :: r#SimpleText :: FIELD_OFFSETS . horizontal_alignment ())) , sp 
                :: ErasedPropertyOffset :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () , sp :: r#SimpleText :: FIELD_OFFSETS . max_lines ())) , sp :: ErasedPropertyOffset 
                :: new (sp :: compose_field_offsets (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 () , sp :: r#SimpleText :: FIELD_OFFSETS . vertical_alignment ()))] ;
                 & CONSTANT_PROPERTIES }
            ) ;
             :: core :: result :: Result :: Ok (()) }
         pub (super) fn user_init (self_rc : sp :: VRcMapped < sp :: ItemTreeVTable , Self >) {
             let _self = self_rc . as_pin_ref () ;
             }
         fn grid_layout_input_for_repeated (self : :: core :: pin :: Pin < & Self > , new_row : bool , result : & mut [sp :: GridLayoutInputData] ,) {
             let _self = self ;
             {
                 r#result [0usize] = sp :: GridLayoutInputData {
                     r#col : ((sp :: builtin_functions :: modulo (((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_index ()) . apply_pin (_self) . get ()) as _ , (2f64) as _)) as i32) as _ , r#colspan : 1f64 
                    as _ , r#new_row : r#new_row as _ , r#row : ((((((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_index ()) . apply_pin (_self) . get ()) as f64) / ((2f64) as f64))) as i32) as _ , r#rowspan 
                    : 1f64 as _ , }
                 }
             }
         }
     impl sp :: ItemTree for InnerMainWindow_root_1_rectangle_8 {
         fn ensure_instantiated (self : :: core :: pin :: Pin < & Self >) -> bool {
             let _self = self ;
             let mut _changed = false ;
             _changed }
         fn get_subtree_range (self : :: core :: pin :: Pin < & Self > , dyn_index : u32) -> sp :: IndexRange {
             let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             }
         fn get_subtree (self : :: core :: pin :: Pin < & Self > , dyn_index : u32 , subtree_index : usize , result : & mut sp :: ItemTreeWeak) {
             let _self = self ;
             match dyn_index {
                 _ => panic ! ("invalid dyn_index {}" , dyn_index) , }
             ;
             }
         fn layout_info (self : :: core :: pin :: Pin < & Self > , orientation : sp :: Orientation) -> sp :: LayoutInfo {
             let _self = self ;
             match orientation {
                 sp :: Orientation :: Horizontal => ((sp :: LayoutInfo {
                     r#max : 340282346638528860000000000000000000000f64 as _ , r#max_percent : 100f64 as _ , r#min : 0f64 as _ , r#min_percent : 0f64 as _ , r#preferred : 0f64 as _ , r#stretch : 1f64 as _ , }
                )) + (((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layoutinfo_h ()) . apply_pin (_self) . get ())) , sp :: Orientation :: Vertical => {
                     let r#layout_info = ((sp :: LayoutInfo {
                         r#max : 340282346638528860000000000000000000000f64 as _ , r#max_percent : 100f64 as _ , r#min : 0f64 as _ , r#min_percent : 0f64 as _ , r#preferred : 0f64 as _ , r#stretch : 1f64 as _ , }
                    )) + (((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layoutinfo_v ()) . apply_pin (_self) . get ())) ;
                     sp :: LayoutInfo {
                         r#max : (r#layout_info) . r#max as _ , r#max_percent : (r#layout_info) . r#max_percent as _ , r#min : 110f64 as _ , r#min_percent : (r#layout_info) . r#min_percent as _ , r#preferred : (r#layout_info) 
                        . r#preferred as _ , r#stretch : (r#layout_info) . r#stretch as _ , }
                     }
                 , }
             }
         fn subtree_index (self : :: core :: pin :: Pin < & Self >) -> usize {
             let _self = self ;
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_index ()) . apply_pin (_self) . get () as usize }
         fn item_geometry (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: LogicalRect {
             let _self = self ;
             let (h , w , x , y) = match index {
                 0u32 => (((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_height ()) . apply_pin (_self) . get () . get ()) as sp :: Coord , ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . 
                rectangle_8_width ()) . apply_pin (_self) . get () . get ()) as sp :: Coord , (match match & _self . parent . upgrade () {
                     Some (x) => Some ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_cache_h ()) . apply_pin (x . as_pin_ref ())) , None => None }
                 {
                     Some (x) => {
                         let cache = x . get () ;
                         cache . get (0usize) . and_then (| base | cache . get (* base as usize + (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_index ()) . apply_pin (_self) . get () as usize * (2f64 as usize) 
                        + 0usize)) . copied () . unwrap_or (0 as _) }
                     , None => :: core :: default :: Default :: default () }
                ) as sp :: Coord , (match match & _self . parent . upgrade () {
                     Some (x) => Some ((InnerMainWindow :: FIELD_OFFSETS . root_1_empty_7_layout_cache_v ()) . apply_pin (x . as_pin_ref ())) , None => None }
                 {
                     Some (x) => {
                         let cache = x . get () ;
                         cache . get (0usize) . and_then (| base | cache . get (* base as usize + (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_index ()) . apply_pin (_self) . get () as usize * (2f64 as usize) 
                        + 0usize)) . copied () . unwrap_or (0 as _) }
                     , None => :: core :: default :: Default :: default () }
                ) as sp :: Coord ,) , 1u32 => (((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layout_cache ()) . apply_pin (_self) . get () [1usize]) as sp :: Coord , ((((((((InnerMainWindow_root_1_rectangle_8 
                :: FIELD_OFFSETS . rectangle_8_width ()) . apply_pin (_self) . get () . get ()) as f64) - ((16f64) as f64))) as f64) - ((16f64) as f64))) as sp :: Coord , (16f64) as sp :: Coord , ((InnerMainWindow_root_1_rectangle_8 
                :: FIELD_OFFSETS . rectangle_8_empty_9_layout_cache ()) . apply_pin (_self) . get () [0usize]) as sp :: Coord ,) , 2u32 => (((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layout_cache 
                ()) . apply_pin (_self) . get () [3usize]) as sp :: Coord , ((((((((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_width ()) . apply_pin (_self) . get () . get ()) as f64) - ((16f64) 
                as f64))) as f64) - ((16f64) as f64))) as sp :: Coord , (16f64) as sp :: Coord , ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8_empty_9_layout_cache ()) . apply_pin (_self) . get () 
                [2usize]) as sp :: Coord ,) , _ => return :: core :: default :: Default :: default () }
             ;
             sp :: euclid :: rect (x , y , w , h) }
         fn accessible_role (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: AccessibleRole {
             let _self = self ;
             match index {
                 1u32 => sp :: r#AccessibleRole :: r#Text , 2u32 => sp :: r#AccessibleRole :: r#Text , _ => sp :: AccessibleRole :: default () , }
             }
         fn accessible_string_property (self : :: core :: pin :: Pin < & Self > , index : u32 , what : sp :: AccessibleStringProperty , result : & mut sp :: SharedString ,) -> bool {
             let _self = self ;
             match (index , what) {
                 (1u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_data ()) . apply_pin (_self) . get ()) . 0 ;
                     true }
                 (2u32 , sp :: AccessibleStringProperty :: r#Label) => {
                     * result = ((InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_data ()) . apply_pin (_self) . get ()) . 1 ;
                     true }
                 _ => false , }
             }
         fn accessibility_action (self : :: core :: pin :: Pin < & Self > , index : u32 , action : & sp :: AccessibilityAction) {
             let _self = self ;
             match (index , action) {
                 _ => () , }
             }
         fn supported_accessibility_actions (self : :: core :: pin :: Pin < & Self > , index : u32) -> sp :: SupportedAccessibilityAction {
             let _self = self ;
             match index {
                 _ => :: core :: default :: Default :: default () , }
             }
         fn visit_children_item (self : :: core :: pin :: Pin < & Self > , index : isize , order : sp :: TraversalOrder , visitor : sp :: ItemVisitorRefMut < '_ >) -> sp :: VisitChildrenResult {
             return sp :: visit_item_tree (& sp :: VRcMapped :: origin (& self . as_ref () . self_weak . get () . unwrap () . upgrade () . unwrap ()) , self . get_item_tree () . as_slice () , index , order , visitor 
            , & mut slint :: private_unstable_api :: no_dynamic_children ,) ;
             }
         fn get_item_ref (self : :: core :: pin :: Pin < & Self > , index : u32) -> :: core :: pin :: Pin < sp :: ItemRef < '_ >> {
             slint :: private_unstable_api :: get_item_ref (self , Self :: item_tree () , Self :: item_array () , index) }
         fn get_item_tree (self : :: core :: pin :: Pin < & Self >) -> sp :: Slice < '_ , sp :: ItemTreeNode > {
             Self :: item_tree () . into () }
         fn parent_node (self : :: core :: pin :: Pin < & Self > , _result : & mut sp :: ItemWeak) {
             if let Some ((parent_component , parent_index)) = self . parent . clone () . upgrade () . map (| sc | (sp :: VRcMapped :: origin (& sc) , sc . tree_index_of_first_child . get ())) {
                 * _result = sp :: ItemRc :: new (parent_component , parent_index + 11u32 - 1) . downgrade () ;
                 }
             }
         fn embed_component (self : :: core :: pin :: Pin < & Self > , _parent_component : & sp :: ItemTreeWeak , _item_tree_index : u32) -> bool {
             todo ! ("Components written in Rust can not get embedded yet.") }
         fn item_element_infos (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn element_testable_properties (self : :: core :: pin :: Pin < & Self > , _index : u32 , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn element_testable_property_value (self : :: core :: pin :: Pin < & Self > , _index : u32 , _property_name : sp :: Slice < '_ , u8 > , _result : & mut sp :: SharedString ,) -> bool {
             false }
         fn window_adapter (self : :: core :: pin :: Pin < & Self > , do_create : bool , result : & mut sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> ,) {
             if do_create {
                 * result = sp :: Some (self . globals . get () . unwrap () . window_adapter_impl ()) ;
                 }
             else {
                 * result = self . globals . get () . unwrap () . maybe_window_adapter_impl () ;
                 }
             }
         fn slint_context (self : :: core :: pin :: Pin < & Self > , result : & mut sp :: Option < sp :: SlintContext > ,) {
             * result = sp :: Some (self . globals . get () . unwrap () . context () . clone ()) ;
             }
         }
     impl InnerMainWindow_root_1_rectangle_8 {
         pub (super) fn new (parent : sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerMainWindow > ,) -> :: core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             let globals = parent . upgrade () . unwrap () . globals . get () . unwrap () . clone () ;
             let mut _self = Self :: default () ;
             _self . parent = parent as sp :: VWeakMapped :: < sp :: ItemTreeVTable , InnerMainWindow > ;
             let _ = _self . globals . set (globals . clone ()) ;
             slint :: private_unstable_api :: new_item_tree (_self , globals . maybe_window_adapter_impl () , globals , Self :: init) }
         pub (super) fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             3usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 3u32 , parent_index : 0u32 , item_array_index : 1u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 3u32 , parent_index : 0u32 , item_array_index : 2u32 , }
            ] ;
             & ITEM_TREE }
         pub (super) fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             const ITEM_ARRAY : [sp :: VOffset < InnerMainWindow_root_1_rectangle_8 , sp :: ItemVTable , sp :: AllowPin > ;
             3usize] = [sp :: VOffset :: new (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . rectangle_8 ()) , sp :: VOffset :: new (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_10 ()) , sp :: 
            VOffset :: new (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . text_11 ())] ;
             & ITEM_ARRAY }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerMainWindow_root_1_rectangle_8) ;
         }
     ;
     impl sp :: PinnedDrop for InnerMainWindow_root_1_rectangle_8 {
         fn drop (self : :: core :: pin :: Pin < & mut InnerMainWindow_root_1_rectangle_8 >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     impl sp :: RepeatedItemTree for InnerMainWindow_root_1_rectangle_8 {
         type Data = (sp :: SharedString , sp :: SharedString ,) ;
         fn update (& self , _index : usize , _data : Self :: Data) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             let _self = self_rc . as_pin_ref () ;
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_index ()) . apply_pin (_self) . set (_index as _) ;
             (InnerMainWindow_root_1_rectangle_8 :: FIELD_OFFSETS . r#model_data ()) . apply_pin (_self) . set (_data) ;
             }
         fn init (& self) {
             let self_rc = self . self_weak . get () . unwrap () . upgrade () . unwrap () ;
             InnerMainWindow_root_1_rectangle_8 :: user_init (sp :: VRcMapped :: map (self_rc , | x | x) ,) ;
             }
         fn layout_item_info (self : :: core :: pin :: Pin < & Self > , o : sp :: Orientation , _child_index : sp :: Option < usize > ,) -> sp :: LayoutItemInfo {
             sp :: LayoutItemInfo {
                 constraint : self . as_ref () . layout_info (o) , .. :: core :: default :: Default :: default () }
             }
         fn grid_layout_input_data (self : :: core :: pin :: Pin < & Self > , new_row : bool , result : & mut [sp :: GridLayoutInputData] ,) {
             self . as_ref () . grid_layout_input_for_repeated (new_row , result) }
         }
     impl InnerMainWindow {
         pub (super) fn new (context : sp :: SlintContext) -> :: core :: result :: Result < sp :: VRc < sp :: ItemTreeVTable , Self > , slint :: PlatformError > {
             let self_rc = sp :: VRc :: new (Self :: default ()) ;
             let self_dyn_rc = sp :: VRc :: into_dyn (self_rc . clone ()) ;
             let globals = SharedGlobals :: new (sp :: VRc :: downgrade (& self_dyn_rc) , context) ;
             let _ = sp :: VRc :: map (self_rc . clone () , | x | x) . as_pin_ref () . globals . set (globals . clone ()) ;
             globals . init_globals () ;
             sp :: register_item_tree (& self_dyn_rc , globals . maybe_window_adapter_impl ()) ;
             Self :: init (sp :: VRc :: map (self_rc . clone () , | x | x) , globals , 0 , 1) ? ;
             :: core :: result :: Result :: Ok (self_rc) }
         pub (super) fn item_tree () -> & 'static [sp :: ItemTreeNode] {
             const ITEM_TREE : [sp :: ItemTreeNode ;
             22usize] = [sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 8u32 , children_index : 1u32 , parent_index : 0u32 , item_array_index : 0u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 9u32 , parent_index : 0u32 , item_array_index : 1u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 11u32 , parent_index : 0u32 , item_array_index : 2u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 11u32 , parent_index : 0u32 , item_array_index : 3u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 12u32 , parent_index : 0u32 , item_array_index : 4u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 3u32 , children_index : 12u32 , parent_index : 0u32 , item_array_index : 5u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 21u32 , parent_index : 0u32 , item_array_index : 6u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 1u32 , children_index : 21u32 , parent_index : 0u32 , item_array_index : 7u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 22u32 , parent_index : 0u32 , item_array_index : 8u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 11u32 , parent_index : 1u32 , item_array_index : 9u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 11u32 , parent_index : 1u32 , item_array_index : 10u32 , }
             , sp :: ItemTreeNode :: DynamicTree {
                 index : 0u32 , parent_index : 3u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 15u32 , parent_index : 5u32 , item_array_index : 11u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 17u32 , parent_index : 5u32 , item_array_index : 12u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : false , children_count : 2u32 , children_index : 19u32 , parent_index : 5u32 , item_array_index : 13u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 17u32 , parent_index : 12u32 , item_array_index : 14u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 17u32 , parent_index : 12u32 , item_array_index : 15u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 19u32 , parent_index : 13u32 , item_array_index : 16u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 19u32 , parent_index : 13u32 , item_array_index : 17u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 21u32 , parent_index : 14u32 , item_array_index : 18u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 21u32 , parent_index : 14u32 , item_array_index : 19u32 , }
             , sp :: ItemTreeNode :: Item {
                 is_accessible : true , children_count : 0u32 , children_index : 22u32 , parent_index : 7u32 , item_array_index : 20u32 , }
            ] ;
             & ITEM_TREE }
         pub (super) fn item_array () -> & 'static [sp :: VOffset < Self , sp :: ItemVTable , sp :: AllowPin >] {
             const ITEM_ARRAY : [sp :: VOffset < InnerMainWindow , sp :: ItemVTable , sp :: AllowPin > ;
             21usize] = [sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . root_1 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . empty_3 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS 
            . text_6 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . empty_7 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . text_13 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS 
            . rectangle_14 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . text_25 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . rectangle_26 ()) , sp :: VOffset :: new (InnerMainWindow 
            :: FIELD_OFFSETS . text_28 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . text_4 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . text_5 ()) , sp :: VOffset :: new (InnerMainWindow 
            :: FIELD_OFFSETS . empty_16 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . empty_19 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . empty_22 ()) , sp :: VOffset :: new (InnerMainWindow 
            :: FIELD_OFFSETS . text_17 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . text_18 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . text_20 ()) , sp :: VOffset :: new (InnerMainWindow 
            :: FIELD_OFFSETS . text_21 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . text_23 ()) , sp :: VOffset :: new (InnerMainWindow :: FIELD_OFFSETS . text_24 ()) , sp :: VOffset :: new (InnerMainWindow 
            :: FIELD_OFFSETS . text_27 ())] ;
             & ITEM_ARRAY }
         }
     const _ : () = {
         use slint :: private_unstable_api :: re_exports :: * ;
         ItemTreeVTable_static ! (static VT for self :: InnerMainWindow) ;
         }
     ;
     impl sp :: PinnedDrop for InnerMainWindow {
         fn drop (self : :: core :: pin :: Pin < & mut InnerMainWindow >) {
             sp :: vtable :: new_vref ! (let vref : VRef < sp :: ItemTreeVTable > for sp :: ItemTree = self . as_ref () . get_ref ()) ;
             if let Some (wa) = self . globals . get () . unwrap () . maybe_window_adapter_impl () {
                 sp :: unregister_item_tree (self . as_ref () , vref , Self :: item_array () , & wa) ;
                 }
             }
         }
     pub struct r#MainWindow (sp :: VRc < sp :: ItemTreeVTable , InnerMainWindow >) ;
     impl r#MainWindow {
         pub fn new () -> :: core :: result :: Result < Self , slint :: PlatformError > {
             Self :: new_with_context (slint :: private_unstable_api :: ensure_context () ?) }
         fn new_with_context (ctx : sp :: SlintContext) -> :: core :: result :: Result < Self , slint :: PlatformError > {
             let inner = InnerMainWindow :: new (ctx) ? ;
             inner . globals . get () . unwrap () . window_adapter_ref () ? ;
             InnerMainWindow :: user_init (sp :: VRc :: map (inner . clone () , | x | x)) ;
             let window = inner . globals . get () . unwrap () . window_adapter_ref () ? ;
             sp :: WindowInner :: from_pub (window . window ()) . ensure_tree_instantiated () ;
             :: core :: result :: Result :: Ok (Self (inner)) }
         # [cfg (false)] pub fn new_with_existing_window (window : & slint :: Window) -> :: core :: result :: Result < Self , slint :: PlatformError > {
             slint :: private_unstable_api :: ensure_context () ? ;
             let inner = InnerMainWindow :: new (sp :: WindowInner :: from_pub (window) . context () . clone ()) ? ;
             inner . globals . get () . unwrap () . create_window_from_existing (window) ? ;
             InnerMainWindow :: user_init (sp :: VRc :: map (inner . clone () , | x | x)) ;
             let window = inner . globals . get () . unwrap () . window_adapter_ref () ? ;
             sp :: WindowInner :: from_pub (window . window ()) . ensure_tree_instantiated () ;
             :: core :: result :: Result :: Ok (Self (inner)) }
         pub fn get_app_version (& self) -> sp :: SharedString {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_app_version ()) . apply_pin (_self) . get () }
         pub fn set_app_version (& self , value : sp :: SharedString) {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_app_version ()) . apply_pin (_self) . set (value as _) }
         pub fn get_battery_capacity (& self) -> sp :: SharedString {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_battery_capacity ()) . apply_pin (_self) . get () }
         pub fn set_battery_capacity (& self , value : sp :: SharedString) {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_battery_capacity ()) . apply_pin (_self) . set (value as _) }
         pub fn get_battery_voltage (& self) -> sp :: SharedString {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_battery_voltage ()) . apply_pin (_self) . get () }
         pub fn set_battery_voltage (& self , value : sp :: SharedString) {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_battery_voltage ()) . apply_pin (_self) . set (value as _) }
         pub fn get_connection_status (& self) -> sp :: SharedString {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_connection_status ()) . apply_pin (_self) . get () }
         pub fn set_connection_status (& self , value : sp :: SharedString) {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_connection_status ()) . apply_pin (_self) . set (value as _) }
         pub fn get_frequency (& self) -> sp :: SharedString {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_frequency ()) . apply_pin (_self) . get () }
         pub fn set_frequency (& self , value : sp :: SharedString) {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_frequency ()) . apply_pin (_self) . set (value as _) }
         pub fn get_input_voltage (& self) -> sp :: SharedString {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_input_voltage ()) . apply_pin (_self) . get () }
         pub fn set_input_voltage (& self , value : sp :: SharedString) {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_input_voltage ()) . apply_pin (_self) . set (value as _) }
         pub fn get_load_percentage (& self) -> sp :: SharedString {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_load_percentage ()) . apply_pin (_self) . get () }
         pub fn set_load_percentage (& self , value : sp :: SharedString) {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_load_percentage ()) . apply_pin (_self) . set (value as _) }
         pub fn get_operating_mode (& self) -> sp :: SharedString {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_operating_mode ()) . apply_pin (_self) . get () }
         pub fn set_operating_mode (& self , value : sp :: SharedString) {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_operating_mode ()) . apply_pin (_self) . set (value as _) }
         pub fn get_output_voltage (& self) -> sp :: SharedString {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_output_voltage ()) . apply_pin (_self) . get () }
         pub fn set_output_voltage (& self , value : sp :: SharedString) {
             let _self = sp :: VRc :: as_pin_ref (& self . 0) ;
             (InnerMainWindow :: FIELD_OFFSETS . root_1_output_voltage ()) . apply_pin (_self) . set (value as _) }
         }
     impl From < r#MainWindow > for sp :: VRc < sp :: ItemTreeVTable , InnerMainWindow > {
         fn from (value : r#MainWindow) -> Self {
             value . 0 }
         }
     impl slint :: StrongHandle for r#MainWindow {
         type WeakInner = sp :: VWeak < sp :: ItemTreeVTable , InnerMainWindow > ;
         fn upgrade_from_weak_inner (inner : & Self :: WeakInner) -> sp :: Option < Self > {
             sp :: Some (Self (inner . upgrade () ?)) }
         }
     impl slint :: ComponentHandle for r#MainWindow {
         fn as_weak (& self) -> slint :: Weak < Self > {
             slint :: Weak :: new (sp :: VRc :: downgrade (& self . 0)) }
         fn clone_strong (& self) -> Self {
             Self (self . 0 . clone ()) }
         fn global < 'a , T : slint :: Global < 'a , Self >> (& 'a self) -> T {
             T :: get (& self) }
         fn run (& self) -> :: core :: result :: Result < () , slint :: PlatformError > {
             self . show () ? ;
             sp :: WindowInner :: from_pub (self . window ()) . context () . run_event_loop () ? ;
             self . hide () ? ;
             :: core :: result :: Result :: Ok (()) }
         fn show (& self) -> :: core :: result :: Result < () , slint :: PlatformError > {
             self . 0 . globals . get () . unwrap () . window_adapter_ref () ? . window () . show () }
         fn hide (& self) -> :: core :: result :: Result < () , slint :: PlatformError > {
             self . 0 . globals . get () . unwrap () . window_adapter_ref () ? . window () . hide () }
         fn window (& self) -> & slint :: Window {
             self . 0 . globals . get () . unwrap () . window_adapter_ref () . unwrap () . window () }
         }
     pub struct SharedGlobals {
         window_adapter : sp :: OnceCell < sp :: WindowAdapterRc > , context : sp :: SlintContext , root_item_tree_weak : sp :: VWeak < sp :: ItemTreeVTable > , }
     impl SharedGlobals {
         fn new (root_item_tree_weak : sp :: VWeak < sp :: ItemTreeVTable > , context : sp :: SlintContext) -> sp :: Rc < Self > {
             sp :: Rc :: new (Self {
                 window_adapter : :: core :: default :: Default :: default () , context , root_item_tree_weak , }
            ) }
         fn init_globals (self : & sp :: Rc < Self >) {
             }
         fn clone_with_window_adapter (& self , window_adapter : sp :: WindowAdapterRc) -> sp :: Rc < Self > {
             sp :: Rc :: new (Self {
                 window_adapter : window_adapter . into () , context : self . context . clone () , root_item_tree_weak : self . root_item_tree_weak . clone () , }
            ) }
         fn window_adapter_impl (& self) -> sp :: Rc < dyn sp :: WindowAdapter > {
             sp :: Rc :: clone (self . window_adapter_ref () . unwrap ()) }
         fn context (& self) -> & sp :: SlintContext {
             & self . context }
         fn scale_factor (& self) -> f32 {
             self . window_adapter_ref () . unwrap () . window () . scale_factor () }
         fn window_adapter_ref (& self) -> sp :: Result < & sp :: Rc < dyn sp :: WindowAdapter > , slint :: PlatformError > {
             self . window_adapter . get_or_try_init (|| {
                 let adapter = self . context . create_window_adapter () ? ;
                 let root_rc = self . root_item_tree_weak . upgrade () . unwrap () ;
                 sp :: WindowInner :: from_pub (adapter . window ()) . set_component (& root_rc) ;
                 :: core :: result :: Result :: Ok (adapter) }
            ) }
         # [cfg (false)] fn create_window_from_existing (& self , window : & slint :: Window) -> sp :: Result < () , slint :: PlatformError > {
             let adapter = sp :: WindowInner :: from_pub (window) . window_adapter () ;
             let root_rc = self . root_item_tree_weak . upgrade () . unwrap () ;
             sp :: WindowInner :: from_pub (adapter . window ()) . set_component (& root_rc) ;
             self . window_adapter . set (adapter) . map_err (| _ | ()) . expect ("The window shouldn't be initialized before this call") ;
             sp :: Ok (()) }
         fn maybe_window_adapter_impl (& self) -> sp :: Option < sp :: Rc < dyn sp :: WindowAdapter >> {
             self . window_adapter . get () . cloned () }
         }
     }
 # [allow (unused_imports)] pub use slint_generatedMainWindow :: {
     r#MainWindow , }
 ;
 # [allow (unused_imports)] pub use slint :: {
     ComponentHandle as _ , Global as _ , ModelExt as _ }
 ;

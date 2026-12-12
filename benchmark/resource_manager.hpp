// Minimal registry for the original graph library's two defaults.
#pragma once
#include "edge_type.hpp"
#include "node_cusp_shape.hpp"
struct TestRegistry {
    Edge_Normal crossing;
    Cusp_Pointed point;
    Edge_Type* default_edge_type() { return &crossing; }
    Cusp_Shape* default_cusp_shape() { return &point; }
};
inline TestRegistry& resource_manager() {static TestRegistry r;return r;}

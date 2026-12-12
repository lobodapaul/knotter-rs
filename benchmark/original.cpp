// Benchmark only. Compile with the upstream graph/*.cpp and Qt 5.
#include <chrono>
#include <cstdio>
#include <vector>
#include <cstdlib>
#include "graph.hpp"
int main(int argc, char **argv) {
    const int n=argc>1?atoi(argv[1]):25, repeats=argc>2?atoi(argv[2]):30;
    Graph graph;
    std::vector<Node*> nodes;
    for(int y=0;y<n;y++) for(int x=0;x<n;x++){
        Node* v = new Node(QPointF(x*64,y*64));
        graph.add_node(v);
        int i=nodes.size();
        nodes.push_back(v);
        if (x) graph.add_edge(new Edge(nodes[i-1],v));
        if (y) graph.add_edge(new Edge(nodes[i-n],v));
    }
    graph.render_knot();
    auto t=std::chrono::steady_clock::now();
    for (int i=0; i<repeats;i++) graph.render_knot();
    double ms=std::chrono::duration<double,std::milli>(std::chrono::steady_clock::now()-t).count();
    printf("%d x %d, %d passes, %.4f ms/pass, bounds %.1f x %.1f\n",n,n,repeats,ms/repeats,graph.boundingRect().width(),graph.boundingRect().height());
    if(argc>3) {
        const auto b=graph.boundingRect();
        QImage img(b.size().toSize(), QImage::Format_ARGB32);
        img.fill(Qt::transparent);
        QPainter painter(&img);
        painter.translate(-b.topLeft());
        painter.setRenderHint(QPainter::Antialiasing);
        graph.paint(&painter,nullptr,nullptr);
        painter.end();
        img.save(argv[3]);
    }
}

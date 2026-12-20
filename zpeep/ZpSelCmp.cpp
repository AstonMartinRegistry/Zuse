// ZpSelCmp: icmp eq/ne (select (icmp eq X, 0), A, B), 0  where B is X / sext X / zext X
//   -> select (icmp eq X,0), (icmp eq/ne A, 0), false/true      (B==0 is impossible when X != 0)
// Rust: <[T] as Ord>::cmp = memcmp m, then (m==0 ? la-lb : m); callers test `== Equal`.
#include "llvm/IR/Function.h"
#include "llvm/IR/Instructions.h"
#include "llvm/IR/IRBuilder.h"
#include "llvm/IR/PatternMatch.h"
#include "llvm/IR/PassManager.h"
#include "llvm/Passes/PassBuilder.h"
#include "llvm/Plugins/PassPlugin.h"
#include <cstdlib>
using namespace llvm; using namespace llvm::PatternMatch;
namespace {
struct ZpSelCmp : PassInfoMixin<ZpSelCmp> {
  PreservedAnalyses run(Function &F, FunctionAnalysisManager &) {
    const char *e = getenv("ZP_SELCMP"); if (e && e[0] == '0') return PreservedAnalyses::all();
    SmallVector<ICmpInst *, 8> W;
    for (BasicBlock &BB : F) for (Instruction &I : BB) if (auto *IC = dyn_cast<ICmpInst>(&I)) W.push_back(IC);
    bool Ch = false;
    for (ICmpInst *IC : W) {
      CmpPredicate P; Value *C, *A, *B;
      if (!match(IC, m_ICmp(P, m_Select(m_Value(C), m_Value(A), m_Value(B)), m_Zero()))) continue;
      if (P != ICmpInst::ICMP_EQ && P != ICmpInst::ICMP_NE) continue;
      Value *X; CmpPredicate CP;
      if (!match(C, m_ICmp(CP, m_Value(X), m_Zero()))) continue;
      bool Inv = false;                       // Inv: condition is X != 0, so the arm that is X-derived is A
      if (CP == ICmpInst::ICMP_NE) { Inv = true; std::swap(A, B); } else if (CP != ICmpInst::ICMP_EQ) continue;
      if (!(B == X || match(B, m_SExt(m_Specific(X))) || match(B, m_ZExt(m_Specific(X))))) continue;
      IRBuilder<> IB(IC);
      Value *NA = IB.CreateICmp(P, A, Constant::getNullValue(A->getType()));
      Value *K = ConstantInt::getBool(IC->getContext(), P == ICmpInst::ICMP_NE); // B==0 false under X!=0
      Value *R = Inv ? IB.CreateSelect(C, K, NA) : IB.CreateSelect(C, NA, K);
      R->takeName(IC); IC->replaceAllUsesWith(R); IC->eraseFromParent(); Ch = true;
    }
    return Ch ? PreservedAnalyses::none() : PreservedAnalyses::all();
  }
};
}
extern "C" LLVM_ATTRIBUTE_WEAK PassPluginLibraryInfo llvmGetPassPluginInfo() {
  return {LLVM_PLUGIN_API_VERSION, "ZpSelCmp", "0.1", [](PassBuilder &PB) {
    PB.registerPipelineParsingCallback([](StringRef N, FunctionPassManager &FPM, ArrayRef<PassBuilder::PipelineElement>) {
      if (N == "zp-selcmp") { FPM.addPass(ZpSelCmp()); return true; } return false; });
    PB.registerPeepholeEPCallback([](FunctionPassManager &FPM, OptimizationLevel) { FPM.addPass(ZpSelCmp()); });
  }};
}

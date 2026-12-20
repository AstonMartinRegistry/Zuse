// ZpPhiCmp3: fold  icmp PRED (phi [ucmp/scmp(a,b)] | [const] | [inner phi of those]...), C
//   into an i1 phi of plain icmps (icmp ult/eq/ugt... a,b), recursing through inner phis that may have
//   other users (the inner i8 phi is kept for them). Upstream InstCombine::foldOpIntoPhi only does this when
//   every cmp-intrinsic incoming has ONE user and at most one non-simplifiable incoming arrives over an
//   unconditional edge; Rust's Ord::cmp + sort_by(..).is_lt / then_with / reverse produce nested phis
//   that miss it. Registered at the peephole EP (after each InstCombine) and as pass "zp-phicmp3".
//   Env ZP_PHICMP3=0 disables (for A/B with the same .so loaded).
#include "llvm/IR/Function.h"
#include "llvm/IR/Instructions.h"
#include "llvm/IR/IntrinsicInst.h"
#include "llvm/IR/IRBuilder.h"
#include "llvm/IR/PassManager.h"
#include "llvm/Passes/PassBuilder.h"
#include "llvm/Plugins/PassPlugin.h"
#include "llvm/ADT/DenseMap.h"
#include "llvm/ADT/SmallPtrSet.h"
#include <cstdlib>
using namespace llvm;

namespace {
struct ZpPhiCmp3 : PassInfoMixin<ZpPhiCmp3> {
  static bool enabled() { const char *e = getenv("ZP_PHICMP3"); return !(e && e[0] == '0'); }

  // which of {-1,0,1} satisfy  r PRED C   (bit0: -1, bit1: 0, bit2: 1)
  static unsigned outcomeSet(CmpInst::Predicate P, const APInt &C) {
    unsigned S = 0; unsigned BW = C.getBitWidth();
    for (int r = -1; r <= 1; ++r)
      if (ICmpInst::compare(APInt(BW, (uint64_t)(int64_t)r, true), C, P)) S |= 1u << (r + 1);
    return S;
  }

  static bool ok(Value *V, PHINode *Root, SmallPtrSetImpl<PHINode *> &Seen, int Depth) {
    if (isa<ConstantInt>(V)) return true;
    if (isa<CmpIntrinsic>(V)) return true;
    if (auto *Q = dyn_cast<PHINode>(V)) {
      if (Depth > 3 || !Seen.insert(Q).second) return false; // cycles / too deep
      for (Value *In : Q->incoming_values())
        if (!ok(In, Root, Seen, Depth + 1)) return false;
      return true;
    }
    return false;
  }

  struct Builder {
    CmpInst::Predicate P; const APInt &C; unsigned S;
    DenseMap<Value *, Value *> Map;
    Builder(CmpInst::Predicate P, const APInt &C, unsigned S) : P(P), C(C), S(S) {}
    Value *get(Value *V) {
      auto It = Map.find(V); if (It != Map.end()) return It->second;
      LLVMContext &Ctx = V->getContext(); Value *R = nullptr;
      if (auto *K = dyn_cast<ConstantInt>(V)) {
        R = ConstantInt::getBool(Ctx, ICmpInst::compare(K->getValue(), C, P));
      } else if (auto *X = dyn_cast<CmpIntrinsic>(V)) {
        bool Sg = X->isSigned(); Value *A = X->getLHS(), *B = X->getRHS();
        IRBuilder<> IB(X->getNextNode());
        switch (S) {
        case 0: R = ConstantInt::getFalse(Ctx); break;
        case 7: R = ConstantInt::getTrue(Ctx); break;
        case 1: R = IB.CreateICmp(Sg ? ICmpInst::ICMP_SLT : ICmpInst::ICMP_ULT, A, B); break;
        case 2: R = IB.CreateICmp(ICmpInst::ICMP_EQ, A, B); break;
        case 4: R = IB.CreateICmp(Sg ? ICmpInst::ICMP_SGT : ICmpInst::ICMP_UGT, A, B); break;
        case 3: R = IB.CreateICmp(Sg ? ICmpInst::ICMP_SLE : ICmpInst::ICMP_ULE, A, B); break;
        case 6: R = IB.CreateICmp(Sg ? ICmpInst::ICMP_SGE : ICmpInst::ICMP_UGE, A, B); break;
        case 5: R = IB.CreateICmp(ICmpInst::ICMP_NE, A, B); break;
        }
      } else {
        auto *Q = cast<PHINode>(V);
        PHINode *N = PHINode::Create(Type::getInt1Ty(Ctx), Q->getNumIncomingValues(), Q->getName() + ".zpc");
        N->insertBefore(Q->getIterator());
        Map[V] = N;
        for (unsigned i = 0; i < Q->getNumIncomingValues(); ++i)
          N->addIncoming(get(Q->getIncomingValue(i)), Q->getIncomingBlock(i));
        return N;
      }
      Map[V] = R; return R;
    }
  };

  PreservedAnalyses run(Function &F, FunctionAnalysisManager &) {
    if (!enabled()) return PreservedAnalyses::all();
    SmallVector<ICmpInst *, 8> Work;
    for (BasicBlock &BB : F) for (Instruction &I : BB)
      if (auto *IC = dyn_cast<ICmpInst>(&I))
        if (auto *PN = dyn_cast<PHINode>(IC->getOperand(0)))
          if (isa<ConstantInt>(IC->getOperand(1)) && PN->hasOneUse() && PN->getType()->isIntegerTy())
            Work.push_back(IC);
    bool Changed = false;
    for (ICmpInst *IC : Work) {
      auto *PN = cast<PHINode>(IC->getOperand(0));
      SmallPtrSet<PHINode *, 8> Seen;
      if (!ok(PN, PN, Seen, 0)) continue;
      // need at least one cmp intrinsic somewhere, otherwise InstCombine handles it
      bool AnyCmp = false;
      for (PHINode *Q : Seen) for (Value *In : Q->incoming_values()) AnyCmp |= isa<CmpIntrinsic>(In);
      if (!AnyCmp) continue;
      const APInt &C = cast<ConstantInt>(IC->getOperand(1))->getValue();
      Builder B(IC->getPredicate(), C, outcomeSet(IC->getPredicate(), C));
      Value *New = B.get(PN);
      New->takeName(IC);
      IC->replaceAllUsesWith(New);
      IC->eraseFromParent();
      if (PN->use_empty()) PN->eraseFromParent();
      Changed = true;
    }
    return Changed ? PreservedAnalyses::none() : PreservedAnalyses::all();
  }
};
} // namespace

extern "C" LLVM_ATTRIBUTE_WEAK PassPluginLibraryInfo llvmGetPassPluginInfo() {
  return {LLVM_PLUGIN_API_VERSION, "ZpPhiCmp3", "0.1", [](PassBuilder &PB) {
            PB.registerPipelineParsingCallback(
                [](StringRef Name, FunctionPassManager &FPM, ArrayRef<PassBuilder::PipelineElement>) {
                  if (Name == "zp-phicmp3") { FPM.addPass(ZpPhiCmp3()); return true; }
                  return false;
                });
            PB.registerPeepholeEPCallback([](FunctionPassManager &FPM, OptimizationLevel) {
              FPM.addPass(ZpPhiCmp3());
            });
          }};
}

import { create } from "zustand";
import type { PageId } from "@/app/navigation";

interface NavigationState {
  page: PageId;
  go: (page: PageId) => void;
}

export const useNavigation = create<NavigationState>()((set) => ({
  page: "mods",
  go: (page) => set({ page }),
}));

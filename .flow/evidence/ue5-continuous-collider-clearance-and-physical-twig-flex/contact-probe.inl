if (!Burst && Brush && b == 3 && (i == 4 || i == 5))
{
    const FVector Center = T.Comp->GetComponentTransform().InverseTransformPosition(ball);
    const TelperionTwigImpulseSlot* Slots = nullptr;
    uint32 Count = 0;
    telperion_wind_twig_slots(S, &Slots, &Count);
    double Lag = 1e8, Wood = 1e8, Leaf = 1e8, Stretch = 1, Reach = 0;
    for (uint32 j = 0; j < Count; ++j)
        if (Slots[j].start[3] > 0)
            Lag = FMath::Min(Lag, (TelperionCoords::PositionToUE(Slots[j].start) - Center).Size());

    auto* Mesh = T.Comp->GetTelperionMesh();
    TelperionWoodView ProbeWood{};
    TelperionFoliageView ProbeLeaves{};
    TelperionElementView E{};
    telperion_mesh_wood(Mesh, &ProbeWood);
    telperion_mesh_foliage(Mesh, &ProbeLeaves);
    telperion_mesh_leaf_element(Mesh, &E);
    for (uint32 j = 0; j < ProbeWood.vertex_count; ++j)
        Wood = FMath::Min(Wood, (T.Comp->EvaluateDeformedPointLocal(ProbeWood.limb_ids[j], ProbeWood.positions + j * 3) - Center).Size());

    TArray<FVector> Rest, Def;
    Rest.SetNum(E.vertex_count);
    Def.SetNum(E.vertex_count);
    for (uint32 j = 0; j < E.vertex_count; ++j)
        Reach = FMath::Max(Reach, TelperionCoords::PositionToUE(E.positions + j * 3).Size());
    for (uint32 j = 0; j < ProbeLeaves.leaf_count; ++j)
    {
        const auto& Item = ProbeLeaves.instances[j];
        const auto Inst = TelperionCoords::MatrixToUETransform(Item.transform);
        const float* P = Item.transform + 12;
        const double Dist = (T.Comp->EvaluateDeformedPointLocal(Item.limb_id, P) - Center).Size();
        if (Dist > FMath::Max(Leaf, 120.) + Reach * Inst.GetMaximumAxisScale()) continue;
        for (uint32 v = 0; v < E.vertex_count; ++v)
        {
            Rest[v] = Inst.TransformVector(TelperionCoords::PositionToUE(E.positions + 3 * v));
            Def[v] = T.Comp->EvaluateDeformedFoliageVertexLocal(Item.limb_id, P, Rest[v]);
            Leaf = FMath::Min(Leaf, (Def[v] - Center).Size());
        }
        for (uint32 v = 0; v < E.index_count; ++v)
        {
            const uint32 a = E.indices[v], z = E.indices[v % 3 == 2 ? v - 2 : v + 1];
            const double Edge = (Rest[a] - Rest[z]).Size();
            if (Edge > 1e-6)
                Stretch = FMath::Max(Stretch, (Def[a] - Def[z]).Size() / Edge);
        }
    }
    UE_LOG(LogTemp, Display, TEXT("CONTACT %d %d %.4f %.4f %.4f %.4f %.6f %.6f %.9f %.4f"), k, i, Center.X, Center.Y, Center.Z, Lag, Wood, Leaf, Stretch, Reach);
}

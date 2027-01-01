(author "antigravity")
(why "Initialize Ship workspace")

(mount Std)

(open Std.Workspace)

(add
  (fn workspace () (returns Unit) (effects Graph)
    (do
      (let _vapour_rice
        (app
          (PackageName "vapour-rice")
          (~source (PackageSource.HandWritten (RelDir "apps/vapour-rice")))))
      (topic
        (~topic Topic.Any)
        (~mode (Std.Option.Some Std.Codebase.TopicMode.Partial))
        (~export (Std.Option.Some Export.Manual)))
      (topic
        (~topic (Topic.Exact TopicName.live))
        (~mode (Std.Option.Some Std.Codebase.TopicMode.Whole))
        (~export (Std.Option.Some Export.Auto)))
      ())))

# frozen_string_literal: true

module Silksong
  BUILD = 'xhc2-e3f2b8'
  SCORES = { "core" => 7, "utils" => 1, "misc" => 7 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 3 }.keys.sort
  end
end

puts Silksong::BUILD if $PROGRAM_NAME == __FILE__
# page-xhc2-e3f2b8

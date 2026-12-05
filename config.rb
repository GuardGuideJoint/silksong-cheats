# frozen_string_literal: true

module Silksong
  BUILD = 'xhc2-e3f2b8'
  SCORES = { "core" => 2, "utils" => 5, "misc" => 7 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 5 }.keys.sort
  end
end

puts Silksong::BUILD if $PROGRAM_NAME == __FILE__
# page-xhc2-e3f2b8
